# heavy_keeper

面向 `no_std` 环境的常驻内存热点键追踪器，实现 HeavyKeeper 指数衰减算法。

以固定大小的 SoA 桶表存储指纹与计数，配合有界最小堆维护 Top-K，冷键写入零堆分配。

支持通过 [fearless_simd](https://crates.io/crates/fearless_simd) 加速批量衰减与批量估算，哈希计算使用 [ihash](https://crates.io/crates/ihash)。

${ ./bench.md }

## 特性

- 固定内存占用：桶表按 `fp_li` 与 `count_li` 分离存储，表容量与 Top-K 槽位在创建时确定
- 指数衰减：编译期定点查表计算衰减概率，内置确定性 `xorshift64*` 伪随机源，运行时无浮点运算
- 冷键零分配：仅在键进入或替换有界最小堆时分配键字节副本
- 可移植向量化：通过 `fearless_simd` 执行批量半衰衰减与批量频率估算，关闭 `std` 时自动回退标量实现
- 零不安全代码：纯安全 Rust 编写，异常边界参数自动钳位，不触发恐慌

## 使用演示

```rust
use heavy_keeper::HeavyKeeper;

fn main() {
  let mut tracker = HeavyKeeper::with_k(3);

  for _ in 0..50 {
    tracker.record(b"hot:home");
  }
  for _ in 0..30 {
    tracker.record(b"hot:search");
  }
  for _ in 0..15 {
    tracker.record(b"hot:profile");
  }
  for i in 0..200u32 {
    let key = format!("cold:{i}");
    tracker.record(key.as_bytes());
  }

  // 输出固定表容量、堆门槛与单键估算值
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // 批量估算一组预计算哈希
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // 按计数值降序输出热点键
  println!("top_li        : {:?}", tracker.top_li());

  // 整体半衰并清空复用
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## 接口说明

- `HeavyKeeper::new(k, width, depth)`：创建指定 Top-K 上限、桶宽与行数的追踪器；宽度与行数自动钳位，宽度向上取整为二的幂
- `HeavyKeeper::with_k(k)`：使用默认 L1 驻留配置创建追踪器
- `record(key)`：计算哈希并记录一次键出现，返回当前估算频率
- `record_with_hash(hash, key)`：使用预计算哈希记录键出现，仅在可能进入 Top-K 时访问最小堆
- `record_hash(hash)`：仅更新桶表计数，不触碰 Top-K 堆
- `estimate(key)`：返回键的当前估算频率
- `estimate_hash(hash)`：按预计算哈希返回估算频率
- `estimate_batch(hash_li, out)`：向量化批量估算公共前缀范围内的哈希频率
- `decay_all()`：使用 `fearless_simd` 将桶计数与 Top-K 计数整体右移减半，并移除归零条目
- `decay_all_scalar()`：标量参考实现的整体半衰，用于对照验证
- `top_li()`：返回按估算频率降序排列的热点键切片与计数
- `min_top_count()`：返回已满最小堆的最小计数，未满或上限为零时返回零
- `clear()`：清空桶表、Top-K 与随机源状态
- `memory_bytes()`：返回桶表与 Top-K 槽位的固定字节容量，不含已保留热点键的可变长字节内容
