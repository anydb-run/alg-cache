# wsieve

基於 SIEVE 淘汰演算法（NSDI 2024）的緊湊雙限額（條目數與總權重）快取庫，支援 `no_std` 與 `alloc`。

內部使用單一槽位陣列存放鍵、值、權重、存取標記與佇列連結，配合 [hashbrown](https://crates.io/crates/hashbrown) 的 `HashTable<u32>` 與 [ihash](https://crates.io/crates/ihash) 的 `IHasher` 索引槽位。每個鍵僅儲存一份，讀取命中只置位 `visited`，不移動鏈表節點；淘汰游標 `hand` 從最舊端向最新端掃描，為被存取過的條目提供二次機會。

## 性能評測

評測環境為 Apple M2 Max，使用 `bench` 設定檔（開啟全量連結時最佳化），在 Zipf 分佈（鍵空間為容量八倍、操作數二十萬）下對比同底層雜湊表的双向鏈表 LRU。

- 容量 4096、權重上限 16384：
  - `wsieve`：11.84 ns/op（84.45 Mops/s），未命中率 23.39%
  - LRU：11.84 ns/op（84.44 Mops/s），未命中率 26.88%
  - 耗時比值：1.00 倍，未命中率降低 3.49 個百分點
- 容量 16384、權重上限 65536：
  - `wsieve`：11.68 ns/op（85.62 Mops/s），未命中率 24.42%
  - LRU：12.36 ns/op（80.90 Mops/s），未命中率 25.40%
  - 加速比：1.06 倍，未命中率降低 0.98 個百分點

## 特性

- 嚴格維護 `len() <= max_entry()` 與 `weight() <= max_weight()` 雙重不變量
- 建構拒絕零限額與超出 `u32::MAX` 的條目上限；寫入或更新拒絕超出 `max_weight` 的權重，且失敗時不修改既有快取狀態
- 命中路徑零鏈表重排、零額外堆分配；支援借用鍵查詢
- 提供回調寫入介面 `insert_on_evict`，在高頻淘汰路徑避免分配 `Vec`
- 支援零權重條目，仍受條目上限約束
- 透過閒置槽位鏈表複用記憶體，`shrink_to_fit` 可回收尾部空槽並壓縮索引
- 純安全 Rust 實作，零 `unsafe`

## 使用示範

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // 標記 page:1 為已存取，淘汰掃描時為其保留二次機會。
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // 插入 page:4 後總權重超出上限（1200 > 1024），淘汰未存取的 page:2。
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // 超出權重上限的寫入會被拒絕，且不改變既有條目。
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## 介面說明

- `WSieve`：快取主體
  - 建構與狀態：`try_new`、`max_entry`、`max_weight`、`len`、`is_empty`、`weight`
  - 查詢：`get`、`get_mut`、`peek`、`contains`、`iter`
  - 寫入與刪除：`insert`、`insert_on_evict`、`remove`、`evict_one`、`trim_to_weight`、`trim_to_len`、`clear`、`shrink_to_fit`
- `InsertOut`：`insert` 的回傳結果，包含 `replaced` 與 `evicted_li`
- `Iter`：按從新到舊順序遍歷駐留條目的迭代器，不修改存取標記
- `Error`：錯誤列舉（`ZeroLimit`、`WeightExceedsMax`、`WeightOverflow`、`CapacityOverflow`），實作 `Display` 與 `core::error::Error`
