# tinylfu

恒定内存的 TinyLFU 频率准入过滤器，基于计数最小草图、看门人布隆过滤器与周期性折半衰减，在极低内存开销下拦截单次扫描流量，提升缓存命中率。

支持无标准库环境运行，折半衰减与清零通过 [fearless_simd](https://crates.io/crates/fearless_simd) 向量指令加速，原始键哈希由 [ihash](https://crates.io/crates/ihash) 提供，全程零不安全代码。

${ ./bench.md }

## 使用演示

```rust
use tinylfu::TinyLfu;

fn main() {
  // 按约 1024 个活跃项初始化过滤器。
  let mut filter = TinyLfu::new(1024);

  // 多次记录热键，单次记录冷键。
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // 查询单项频率估计。
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // 仅当候选频率严格高于被淘汰项时准入。
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // 批量记录与批量查询预哈希键。
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // 通过向量指令折半草图并清空看门人过滤器。
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## 接口说明

- `TinyLfu::new`：按预期热键规模自动推导草图宽度、看门人位宽与折半阈值。
- `TinyLfu::with_params`：显式指定草图宽度、看门人位宽与衰减阈值，自动向上取整为二的幂并安全处理零值或极小参数；看门人位宽为零时跳过看门人过滤，阈值为零时关闭自动折半。
- `record_hash`、`record_key`：记录单次访问并返回饱和后的当前频率估计。
- `record_batch`：批量记录预哈希键，在未触发衰减窗口的区间内走交错快路径。
- `estimate_hash`、`estimate_key`：查询单项当前频率估计。
- `estimate_batch`：按交错方式批量查询两切片重叠前缀的频率估计。
- `admit_hash`、`admit_key`：当候选频率严格高于淘汰项时返回真。
- `reset`：使用向量指令将草图计数器统一折半，清零看门人过滤器并将采样计数折半。
- `clear`：清零草图、看门人过滤器与采样计数。
- `memory_bytes`：返回草图与看门人缓冲区占用的堆内存字节数。

## 设计要点

- 频率计数采用四位饱和计数器，上限固定为十五，防止热点键长期垄断并保持极小内存占用。
- 每个八字节块内打包四行计数器，单次查询与更新落在同一缓存行内，同时对外呈现连续字节数组以配合向量折半。
- 看门人过滤器拦截首次出现的键，避免一次性扫描数据污染主草图，折半时同步清零。
- 默认开启 `std` 特性以动态探测向量指令集，关闭默认特性后回退到纯安全标量路径，完整兼容无标准库环境。
