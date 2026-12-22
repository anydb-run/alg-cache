# wsieve

基于 SIEVE 淘汰算法（NSDI 2024）的紧凑双限额（条目数与总权重）缓存库，支持 `no_std` 与 `alloc`。

内部使用单一槽位数组存放键、值、权重、访问标记与队列链接，配合 [hashbrown](https://crates.io/crates/hashbrown) 的 `HashTable<u32>` 与 [ihash](https://crates.io/crates/ihash) 的 `IHasher` 索引槽位。每个键仅存储一份，读取命中只置位 `visited`，不移动链表节点；淘汰游标 `hand` 从最旧端向最新端扫描，为被访问过的条目提供二次机会。

## 性能评测

评测环境为 Apple M2 Max，使用 `bench` 配置文件（开启全量链接时优化），在 Zipf 分布（键空间为容量八倍、操作数二十万）下对比同底层哈希表的双向链表 LRU。

- 容量 4096、权重上限 16384：
  - `wsieve`：11.84 ns/op（84.45 Mops/s），未命中率 23.39%
  - LRU：11.84 ns/op（84.44 Mops/s），未命中率 26.88%
  - 耗时比值：1.00 倍，未命中率降低 3.49 个百分点
- 容量 16384、权重上限 65536：
  - `wsieve`：11.68 ns/op（85.62 Mops/s），未命中率 24.42%
  - LRU：12.36 ns/op（80.90 Mops/s），未命中率 25.40%
  - 加速比：1.06 倍，未命中率降低 0.98 个百分点

## 特性

- 严格维护 `len() <= max_entry()` 与 `weight() <= max_weight()` 双重不变量
- 构造拒绝零限额与超出 `u32::MAX` 的条目上限；写入或更新拒绝超出 `max_weight` 的权重，且失败时不修改既有缓存状态
- 命中路径零链表重排、零额外堆分配；支持借用键查询
- 提供回调写入接口 `insert_on_evict`，在高频淘汰路径避免分配 `Vec`
- 支持零权重条目，仍受条目上限约束
- 通过空闲槽位链表复用内存，`shrink_to_fit` 可回收尾部空槽并压缩索引
- 纯安全 Rust 实现，零 `unsafe`

## 使用演示

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // 标记 page:1 为已访问，淘汰扫描时为其保留二次机会。
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // 插入 page:4 后总权重超出上限（1200 > 1024），淘汰未访问的 page:2。
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // 超出权重上限的写入会被拒绝，且不改变既有条目。
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## 接口说明

- `WSieve`：缓存主体
  - 构造与状态：`try_new`、`max_entry`、`max_weight`、`len`、`is_empty`、`weight`
  - 查询：`get`、`get_mut`、`peek`、`contains`、`iter`
  - 写入与删除：`insert`、`insert_on_evict`、`remove`、`evict_one`、`trim_to_weight`、`trim_to_len`、`clear`、`shrink_to_fit`
- `InsertOut`：`insert` 的返回结果，包含 `replaced` 与 `evicted_li`
- `Iter`：按从新到旧顺序遍历驻留条目的迭代器，不修改访问标记
- `Error`：错误枚举（`ZeroLimit`、`WeightExceedsMax`、`WeightOverflow`、`CapacityOverflow`），实现 `Display` 与 `core::error::Error`
