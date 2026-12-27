# wsieve

SIEVE eviction algorithm (NSDI 2024) အပေါ် အခြေခံ တည်ဆောက်ထားသော compact dual-limit (entry count နှင့် total weight) cache library။ `no_std` နှင့် `alloc` ကို ပံ့ပိုးသည်။

Internal ကို single slot array မှတစ်ဆင့် key, value, weight, access mark နှင့် queue link ကို သိမ်းဆည်းထားပြီး [hashbrown](https://crates.io/crates/hashbrown) ၏ `HashTable<u32>` နှင့် [ihash](https://crates.io/crates/ihash) ၏ `IHasher` ဖြင့် slot ကို index လုပ်သည်။ Each key သည် မျိုးတစ်ခုသာ store လုပ်ထားပြီး read hit ဖြစ်လျှင် `visited` သာ set လုပ်၊ linked list node ကို မရွှေ့သည်။ Eviction cursor `hand` သည် အဟောင်းဆုံးဘက်မှ အသစ်ဆုံးဘက်သို့ scan လုပ်ပြီး access လုပ်ထားသော entry များကို opportunity နောက်တစ်ခါပေးသည်။

## Performance တိုင်းတာမှု

Evaluation environment သည် Apple M2 Max ဖြစ်ပြီး `bench` profile (full link ပြီးလျှင် optimize) ကို အသုံးပြုသည်၊ Zipf distribution (key space သည် capacity ၏ ၈ ဆ၊ operations ၂၀၀,၀၀၀) တွင် same underlying hash table ၏ doubly-linked list LRU နှင့် နှိုင်းယှဉ်သည်။

- စွမ်းအား 4096၊ weight အကန့်အသတ် 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), miss rate 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), miss rate 26.88%
  - Time ratio: 1.00x, miss rate ကျဆင်းမှု 3.49 percentage points
- စွမ်းအား 16384၊ weight အကန့်အသတ် 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), miss rate 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), miss rate 25.40%
  - Speedup ratio: 1.06x, miss rate ကျဆင်းမှု 0.98 percentage points

## Features

- `len() <= max_entry()` နှင့် `weight() <= max_weight()` dual invariants ကို strictly maintain လုပ်သည်
- Construction သည် zero limit နှင့် `u32::MAX` ကို ကျော်လွန်သော entry limit ကို reject လုပ်သည်၊ write သို့မဟုတ် update သည် `max_weight` ကို ကျော်လွန်သော weight ကို reject လုပ်ပြီး မအောင်မြင်လျှင် existing cache state ကို မပြောင်းလဲရ
- Hit path တွင် linked list reorder သုည၊ additional heap allocation သုည၊ borrowed key query ကို ပံ့ပိုးသည်
- Callback write interface `insert_on_evict` ကို မှုတ်ပေးထားပြီး high-frequency eviction path တွင် `Vec` allocation ကို ကာကွယ်သည်
- Zero-weight entry များကို ပံ့ပိုးသော်လည်း entry limit နှင့် ကျန်ရှိသည်
- Free slot linked list မှတစ်ဆင့် memory ကို reuse လုပ်ပြီး `shrink_to_fit` ဖြင့် trailing empty slot များကို reclaim လုပ်၊ index ကို compress လုပ်နိုင်သည်
- Pure safe Rust implementation၊ `unsafe` သုည

## Usage example

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1 ကို accessed ဟု mark လုပ်ပြီး eviction scan တွင် opportunity နောက်တစ်ခါပေးထားသည်။
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // page:4 ကို insert လုပ်ပြီးနောက် total weight သည် limit ကို ကျော်လွန်သည် (1200 > 1024)，access မထားသော page:2 ကို evict လုပ်သည်။
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Weight limit ကို ကျော်လွန်သော write များကို reject လုပ်ပြီး existing entry များကို မပြောင်းလဲရ။
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Interface description

- `WSieve`: Cache ၏ main body
  - Construction နှင့် state: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Query: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Write နှင့် delete: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: `insert` ၏ return result၊ `replaced` နှင့် `evicted_li` ပါဝင်သည်
- `Iter`: Resided entry များကို new-to-old စီစဉ်ဖြင့် iterate လုပ်သော iterator၊ access mark ကို မပြောင်းလဲရ
- `Error`: Error enum (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`)၊ `Display` နှင့် `core::error::Error` ကို implement လုပ်ထားသည်
