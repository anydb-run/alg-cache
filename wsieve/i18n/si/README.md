# wsieve

SIEVE eviction algorithm (NSDI 2024) මත පදනම් වූ compact dual-limit (entry count සහ total weight) cache library; `no_std` සහ `alloc` සහාය දක්වයි.

අභ්‍යන්තරයේ තනි slot array එකක key, value, weight, access flags සහ queue links ගබ්ගු කරන අතර, [hashbrown](https://crates.io/crates/hashbrown) හි `HashTable<u32>` සහ [ihash](https://crates.io/crates/ihash) හි `IHasher` මගින් slot index කරයි. එක් key එකක් පමණක් එකම copy එකක් ගබ්ගු වේ; read hit ලැබුණු විට `visited` flag එක පමණක් සකසන අතර linked list node එක චලනය නොකරයි; eviction cursor `hand` පරණතමෙන් නවතම දෙසට scan කර, accessed entries වලට second chance එකක් ලබා දේ.

## සාමාන්‍යතා විමානය

විමාන environment එක Apple M2 Max; `bench` profile (full link විට optimization උපරිම) භාවිතයෙන්, Zipf distribution (key space = capacity × 8, operations = 200,000) යටතේ එම underlying hash table මත doubly-linked list LRU සමඟ සංසන්දනය කරයි.

- ධාරිතාව 4096, weight ඉහළ සීමාව 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), miss rate 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), miss rate 26.88%
  - Time ratio: 1.00x, miss rate 3.49 percentage points කින් අඩුවේ
- ධාරිතාව 16384, weight ඉහළ සීමාව 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), miss rate 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), miss rate 25.40%
  - Speedup: 1.06x, miss rate 0.98 percentage points කින් අඩුවේ

## විශේෂාංග

- `len() <= max_entry()` සහ `weight() <= max_weight()` dual invariants දැඩි ලෙස maintain කරයි
- Construction ශුන්‍ය limits සහ `u32::MAX` ඉක්මවූ entry limits ප්‍රතික්ෂේප කරයි; write හෝ update `max_weight` ඉක්මවූ weights ප්‍රතික්ෂේප කරන අතර, failure විට existing cache state එක වෙනස් නොකරයි
- Hit path එකේ linked list reordering ශුන්‍ය, extra heap allocation ශුන්‍ය; borrowed key queries සහාය දක්වයි
- Callback write interface `insert_on_evict` සපයයි; high-frequency eviction path එකේදී `Vec` allocation වළක්වයි
- Zero-weight entries සහාය දක්වයි, entry limit ට සීමා වේ
- Free slot linked list හරහා memory ප්‍රති-භාවිතා කරයි; `shrink_to_fit` මගින් tail empty slots ප්‍රති-බල ලබා ගත හැකි අතර index compress කරයි
- Pure safe Rust implementation, `unsafe` ශුන්‍යයි

## භාවිතා උදාහරණ

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1 ක් visited ලෙස සලකුණු කරයි; eviction scan එකේදී second chance එකක් ලබා දේ.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // page:4 insert කළ පසු total weight limit ඉක්මවයි (1200 > 1024); unvisited page:2 eviction වේ.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Weight limit ඉක්මවූ writes ප්‍රතික්ෂේප වන අතර, existing entries වෙනස් නොවේ.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Interface විස්තර

- `WSieve`: cache core
  - Construction සහ state: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Queries: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Write සහ delete: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: `insert` හි return value, `replaced` සහ `evicted_li` අඩංගුයි
- `Iter`: newest → oldest අනුව resident entries traverse කරන iterator; access flags වෙනස් නොකරයි
- `Error`: error enum (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), `Display` සහ `core::error::Error` implement කරයි
