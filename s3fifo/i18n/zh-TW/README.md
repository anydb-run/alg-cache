# s3fifo

按位元組權重計費的抗掃描污染 S3-FIFO 單執行緒記憶體快取。

基於 S3-FIFO 三佇列結構（small 佇列吸收一次性順序掃描、main 佇列保留高頻熱點條目、ghost 佇列記錄從 small 驅逐的摘要以實現再存取直通晉升），在寫入與驅逐時嚴格維持總位元組佔用不超限。內部採用單次雜湊索引、侵入式雙向佇列與槽位重用，避免熱點路徑上的鍵複製與重複雜湊計算。

## 使用範例

```rust
use s3fifo::S3Fifo;

fn main() {
  // 建立 1000 位元組上限的快取（small 佇列約 100 位元組，main 佇列約 900 位元組）。
  let mut cache = S3Fifo::new(1000);

  // 寫入熱點條目並透過 get 提升存取頻率。
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek 僅讀取值，不會增加存取頻率。
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // 單次順序掃描填滿 small 佇列，不會驅逐 main 中的熱點條目。
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // 執行期間縮減預算，超出部分會立即按策略驅逐。
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // 主動刪除條目並清空快取。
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

## 介面說明

- `S3Fifo::new`：建立指定最大位元組預算的快取實例（下限為 1 位元組）。
- `max_byte` 與 `used_byte`：查詢目前預算上限與已佔用位元組數。
- `len` 與 `is_empty`：查詢目前存活條目數與判空狀態。
- `set_max_byte`：動態調整位元組預算並立即驅逐超出條目。
- `get` 與 `peek`：讀取快取值；`get` 會遞增頻率計數，`peek` 不改變驅逐狀態。
- `insert`：按顯式 `weight_byte` 寫入或覆蓋條目；單條超限時刪除舊鍵並傳回 `false`。
- `remove` 與 `clear`：移除指定鍵並釋放位元組計數，或清空全部條目與 ghost 記錄。

## 依賴

- [ihash](https://crates.io/crates/ihash)
