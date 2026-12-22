# size_lru

按字节预算缓存变长对象。LHD 根据最近的访问间隔和历史命中情况，优先淘汰每字节预期命中次数较低的条目。

对象存储可用它缓存元数据或热点分片。缓存键应包含对象版本和分片位置，避免覆盖写后读到旧内容。

## 使用

完整可运行代码见 [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs)。

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // 淘汰前可读取即将移除的值
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("淘汰 key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // 再写入一条触发淘汰
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## 大小参数

`set` 的 `size` 表示值本身占用的字节数。缓存自动为每条记录增加 `ENTRY_OVERHEAD`（96 字节）固定开销并计入预算。

单条记录连同开销超出预算时不会写入。若该键已存在，则移除旧条目并触发回调。

预算只约束条目记账总额。容器预留空间、统计表和未申报的堆分配会影响实际内存占用。缓存大对象时可按分片计费，避免把超过 `u32` 范围的长度截断。

## 淘汰回调

`OnRm` 在删除或淘汰前触发，可通过 `cache.peek(key)` 读取即将移除的值。回调只拿到只读缓存引用，不能修改缓存状态。可容纳的覆盖写不触发回调。

不需要回调时使用 `Lhd::new(max)`，默认回调 `NoOnRm` 不产生额外动作。

## 接口

- `Lhd::new(max)`：创建指定字节预算的缓存。
- `Lhd::with_on_rm(max, on_rm)`：创建带删除回调的缓存。
- `get(&mut self, key)`：读取值并更新命中统计。
- `peek(&self, key)`：读取值，不更新命中统计。
- `set(&mut self, key, val, size)`：写入或更新条目，超出预算时淘汰。
- `rm(&mut self, key)`：按键删除。
- `size(&self)`、`max(&self)`、`set_max(&mut self, max)`、`len(&self)`、`is_empty(&self)`：查看或动态调整字节预算（缩容时立即按 LHD 淘汰并触发 `OnRm`），查看条目数与是否为空。
- `MemProbe`、`SysMemProbe`、`AdaptiveCfg`、`AdaptiveBudget`：跨平台空闲内存采样（Linux 综合 cgroup v2 与 `/proc/meminfo`，macOS 读取 `host_statistics64`）与带上下界钳位、分片均分及迟滞防抖的自适应调容控制器。
- `SizeLru`：通用缓存接口，`Lhd` 与 `NoCache` 均已实现。
- `NoCache`：空操作缓存，可在泛型代码中关闭缓存或作为基线。
- `ENTRY_OVERHEAD`：每条记录的固定开销常量。

## 设计

- 热元数据与冷载荷分离。采样淘汰时只扫描 16 字节一条的元数据数组，减少缓存行未命中。
- 索引把 32 位哈希与 32 位槽位打包进一个 `u64`，键只保存在载荷中，避免重复克隆。线性探测配合后移删除，无墓碑堆积。
- 载荷保存键的哈希值，淘汰和移动末尾条目时无需重新扫描对象路径。
- 冷启动共用只读密度表。各年龄类别按需分配命中、淘汰和密度数组。周期性衰减仅处理已启用的类别。
- 小缓存遍历候选，大缓存随机采样，最多比较 256 个条目。遇到零密度即可停止。扩大已有条目时先将它移出候选集，避免立即被淘汰。

## 复杂度

哈希分布均匀且键长固定时，查询和删除的期望时间为 O(1)。一次写入淘汰 e 个条目，期望摊还时间为 O(1 + e)。长键还需计入哈希和比较成本，回调、析构和周期性统计更新也会影响单次延迟。

连续数组和索引占用与历史峰值条目数成正比，删除后保留容量。每个统计数组占 16 KiB，全部启用时每个实例合计 672 KiB。

依赖 [fastrand](https://crates.io/crates/fastrand) 采样，[ihash](https://crates.io/crates/ihash) 计算哈希。

## 背景

1966 年，László Bélády 提出最优缓存淘汰策略 MIN/OPT：淘汰未来最晚被访问的条目。该策略需要预知未来请求，无法直接实现。

2018 年，Nathan Beckmann 等人在 NSDI 发表 [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann)，把缓存淘汰建模为固定内存下最大化命中数的优化问题，用历史访问估计期望命中数，再除以条目大小得到命中密度，据此选择淘汰对象。
