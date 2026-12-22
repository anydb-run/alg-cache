# s3fifo

按字节权重计费的抗扫描污染 S3-FIFO 单线程内存缓存。

基于 S3-FIFO 三队列结构（small 队列吸收一次性顺序扫描、main 队列保留高频热点条目、ghost 队列记录从 small 驱逐的摘要以实现再访问直通晋升），在写入与驱逐时严格维持总字节占用不超限。内部采用单次哈希索引、侵入式双向队列与槽位复用，避免热点路径上的键克隆与重复哈希计算。

## 使用示例

```rust
use s3fifo::S3Fifo;

fn main() {
  // 创建 1000 字节上限的缓存（small 队列约 100 字节，main 队列约 900 字节）。
  let mut cache = S3Fifo::new(1000);

  // 写入热点条目并通过 get 提升访问频次。
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek 仅读取值，不会增加访问频次。
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // 单次顺序扫描填充 small 队列，不会驱逐 main 中的热点条目。
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // 运行时缩容预算，超出部分会立即按策略驱逐。
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // 主动删除条目并清空缓存。
  let removed = cache.remove(&3);
  println!("removed key 3: {removed:?}");
  cache.clear();
  println!(
    "after clear -> empty: {}, used_byte: {}",
    cache.is_empty(),
    cache.used_byte()
  );
}
```

## 接口说明

- `S3Fifo::new`：创建指定最大字节预算的缓存实例（下限为 1 字节）。
- `max_byte` 与 `used_byte`：查询当前预算上限与已占用字节数。
- `len` 与 `is_empty`：查询当前存活条目数与判空状态。
- `set_max_byte`：动态调整字节预算并立即驱逐超出条目。
- `get` 与 `peek`：读取缓存值；`get` 会递增频次计数，`peek` 不改变驱逐状态。
- `insert`：按显式 `weight_byte` 写入或覆盖条目；单条超限时删除旧键并返回 `false`。
- `remove` 与 `clear`：移除指定键并释放字节计数，或清空全部条目与 ghost 记录。

## 依赖

- [ihash](https://crates.io/crates/ihash)
