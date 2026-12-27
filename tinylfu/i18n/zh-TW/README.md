# tinylfu

恆定記憶體的 TinyLFU 頻率准入過濾器，基於計數最小草圖、看門人布隆過濾器與週期性折半衰減，在極低記憶體開銷下攔截單次掃描流量，提升快取命中率。

支援無標準函式庫環境執行，折半衰減與清零透過 [fearless_simd](https://crates.io/crates/fearless_simd) 向量指令加速，原始鍵雜湊由 [ihash](https://crates.io/crates/ihash) 提供，全程零不安全程式碼。

${ ./bench.md }

## 使用範例

```rust
use tinylfu::TinyLfu;

fn main() {
  // 按約 1024 個活躍項初始化過濾器。
  let mut filter = TinyLfu::new(1024);

  // 多次記錄熱鍵，單次記錄冷鍵。
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // 查詢單項頻率估計。
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // 僅當候選頻率嚴格高於被淘汰項時准入。
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // 批量記錄與批量查詢預雜湊鍵。
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // 透過向量指令折半草圖並清空看門人過濾器。
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## 介面說明

- `TinyLfu::new`：按預期熱鍵規模自動推導草圖寬度、看門人位寬與折半閾值。
- `TinyLfu::with_params`：顯式指定草圖寬度、看門人位寬與衰減閾值，自動向上取整為二的冪並安全處理零值或極小參數；看門人位寬為零時跳過看門人過濾，閾值為零時關閉自動折半。
- `record_hash`、`record_key`：記錄單次存取並返回飽和後的當前頻率估計。
- `record_batch`：批量記錄預雜湊鍵，在未觸發衰減窗口的區間內走交錯快路徑。
- `estimate_hash`、`estimate_key`：查詢單項當前頻率估計。
- `estimate_batch`：按交錯方式批量查詢兩切片重疊前綴的頻率估計。
- `admit_hash`、`admit_key`：當候選頻率嚴格高於淘汰項時返回真。
- `reset`：使用向量指令將草圖計數器統一折半，清零看門人過濾器並將採樣計數折半。
- `clear`：清零草圖、看門人過濾器與採樣計數。
- `memory_bytes`：返回草圖與看門人緩衝區佔用的堆記憶體位元組數。

## 設計要點

- 頻率計數採用四位飽和計數器，上限固定為十五，防止熱點鍵長期壟斷並保持極小記憶體佔用。
- 每個八位元組區塊內打包四行計數器，單次查詢與更新落在同一快取行內，同時對外呈現連續位元組陣列以配合向量折半。
- 看門人過濾器攔截首次出現的鍵，避免一次性掃描資料污染主草圖，折半時同步清零。
- 預設開啟 `std` 特性以動態探測向量指令集，關閉預設特性後回退到純安全標量路徑，完整相容無標準函式庫環境。
