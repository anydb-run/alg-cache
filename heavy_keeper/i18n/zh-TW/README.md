# heavy_keeper

面向 `no_std` 環境的常駐記憶體熱點鍵追蹤器，實現 HeavyKeeper 指數衰減演算法。

以固定大小的 SoA 桶表儲存指紋與計數，配合有界最小堆維護 Top-K，冷鍵寫入零堆分配。

支援透過 [fearless_simd](https://crates.io/crates/fearless_simd) 加速批次衰減與批次估算，雜湊計算使用 [ihash](https://crates.io/crates/ihash)。

${ ./bench.md }

## 特性

- 固定記憶體佔用：桶表按 `fp_li` 與 `count_li` 分離儲存，表容量與 Top-K 槽位在建立時確定
- 指數衰減：編譯期定點查表計算衰減機率，內建確定性 `xorshift64*` 偽隨機源，執行時無浮點運算
- 冷鍵零分配：僅在鍵進入或取代有界最小堆時分配鍵位元組副本
- 可移植向量化：透過 `fearless_simd` 執行批次半衰減與批次頻率估算，關閉 `std` 時自動回退標量實現
- 零不安全程式碼：純安全 Rust 編寫，異常邊界參數自動夾位，不觸發恐慌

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

  // 輸出固定表容量、堆門檻與單鍵估算值
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // 批次估算一組預計算雜湊
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // 依計數值降序輸出熱點鍵
  println!("top_li        : {:?}", tracker.top_li());

  // 整體半衰減並清空重用
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## 介面說明

- `HeavyKeeper::new(k, width, depth)`：建立指定 Top-K 上限、桶寬與行數的追蹤器；寬度與行數自動夾位，寬度向上取整為二的冪
- `HeavyKeeper::with_k(k)`：使用預設 L1 駐留設定建立追蹤器
- `record(key)`：計算雜湊並記錄一次鍵出現，回傳目前估算頻率
- `record_with_hash(hash, key)`：使用預計算雜湊記錄鍵出現，僅在可能進入 Top-K 時存取最小堆
- `record_hash(hash)`：僅更新桶表計數，不觸碰 Top-K 堆
- `estimate(key)`：回傳鍵的目前估算頻率
- `estimate_hash(hash)`：按預計算雜湊回傳估算頻率
- `estimate_batch(hash_li, out)`：向量化批次估算公共前綴範圍內的雜湊頻率
- `decay_all()`：使用 `fearless_simd` 將桶計數與 Top-K 計數整體右移減半，並移除歸零條目
- `decay_all_scalar()`：標量參考實現的整體半衰減，用於對照驗證
- `top_li()`：回傳按估算頻率降序排列的熱點鍵切片與計數
- `min_top_count()`：回傳已滿最小堆的最小計數，未滿或上限為零時回傳零
- `clear()`：清空桶表、Top-K 與隨機源狀態
- `memory_bytes()`：回傳桶表與 Top-K 槽位的固定位元組容量，不含已保留熱點鍵的可變長位元組內容
