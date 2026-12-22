# size_lru

按位元組預算快取變長物件。LHD 根據最近的存取間隔與歷史命中情況，優先淘汰每位元組預期命中次數較低的項目。

物件儲存可用它快取金鑰資料或熱門分片。快取金鑰應包含物件版本與分片位置，避免覆寫後讀取到舊內容。

## 使用

完整可執行程式碼請見 [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs)。

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // 淘汰前可讀取即將移除的值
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

  // 再寫入一條觸發淘汰
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## 大小參數

`set` 的 `size` 表示值本身佔用的位元組數。快取會自動為每筆記錄增加 `ENTRY_OVERHEAD`（96 位元組）的固定開銷，並將其計入預算。

單筆記錄連同開銷超出預算時不會寫入。若該金鑰已存在，則會移除舊項目並觸發回調。

預算僅約束項目記帳總額。容器預留空間、統計表與未申報的堆配置會影響實際記憶體佔用。快取大型物件時可按分片計費，避免將超過 `u32` 範圍的長度截斷。

## 淘汰回調

`OnRm` 在刪除或淘汰前觸發，可透過 `cache.peek(key)` 讀取即將移除的值。回調只能取得快取的唯讀引用，無法修改快取狀態。可容納的覆寫不會觸發回調。

不需要回調時可使用 `Lhd::new(max)`，預設回調 `NoOnRm` 不會產生額外動作。

## 介面

- `Lhd::new(max)`：建立指定位元組預算的快取。
- `Lhd::with_on_rm(max, on_rm)`：建立帶有刪除回調的快取。
- `get(&mut self, key)`：讀取值並更新命中統計。
- `peek(&self, key)`：讀取值，但不更新命中統計。
- `set(&mut self, key, val, size)`：寫入或更新項目，超出預算時進行淘汰。
- `rm(&mut self, key)`：按金鑰刪除。
- `size(&self)`、`max(&self)`、`set_max(&mut self, max)`、`len(&self)`、`is_empty(&self)`：查看或動態調整位元組預算（縮容時會立即依 LHD 淘汰並觸發 `OnRm`），以及查看項目數量與是否為空。
- `MemProbe`、`SysMemProbe`、`AdaptiveCfg`、`AdaptiveBudget`：跨平台閒置記憶體採樣（Linux 綜合 cgroup v2 與 `/proc/meminfo`，macOS 讀取 `host_statistics64`）以及具備上下界鉗位、分片均分與遲滯防抖的適應式調容控制器。
- `SizeLru`：通用快取介面，`Lhd` 與 `NoCache` 均已實作。
- `NoCache`：空動作快取，可用於泛型程式碼中關閉快取或作為基準。
- `ENTRY_OVERHEAD`：每筆記錄的固定開銷常量。

## 設計

- 熱門金鑰資料與冷載荷分離。採樣淘汰時只掃描每筆 16 位元組的金鑰資料陣列，減少快取行未命中。
- 索引將 32 位雜湊與 32 位槽位打包成一個 `u64`，金鑰只保留在載荷中，避免重複複製。線性探針搭配後移刪除，不會造成墓碑堆積。
- 載荷保留金鑰的雜湊值，淘汰與移動結尾項目時無需重新掃描物件路徑。
- 冷啟動共用唯讀密度表。各年齡類別按需分配命中、淘汰與密度陣列。週期性衰減只會處理已啟用的類別。
- 小型快取遍歷候選項目，大型快取隨機採樣，最多比較 256 個項目。遇到零密度即可停止。擴大現有項目時會先將其移出候選集，避免立即被淘汰。

## 複雜度

當雜湊分佈均勻且金鑰長度固定時，查詢與刪除的預期時間為 O(1)。一次寫入淘汰 e 個項目時，預期攤還時間為 O(1 + e)。長金鑰還需計入雜湊與比較成本，回調、析構與週期性統計更新也會影響單次延遲。

連續陣列與索引的佔用量與歷史峰值項目數成正比，刪除後仍會保留容量。每個統計陣列佔用 16 KiB，全部啟用時每個實例合計 672 KiB。

依賴 [fastrand](https://crates.io/crates/fastrand) 進行採樣，以及 [ihash](https://crates.io/crates/ihash) 計算雜湊。

## 背景

1966 年，László Bélády 提出最佳快取淘汰策略 MIN/OPT：淘汰未來最晚被存取的項目。此策略需要預知未來請求，無法直接實現。

2018 年，Nathan Beckmann 等人在 NSDI 發表 [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann)，將快取淘汰建模為在固定記憶體下最大化命中數的優化問題，利用歷史存取資料估計預期命中數，再除以項目大小得到命中密度，並據此選擇淘汰對象。
