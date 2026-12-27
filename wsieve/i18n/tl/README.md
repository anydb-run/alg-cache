# wsieve

Isang kompakto na dual-limit (bilang ng entry at kabuuang timbang) na cache library batay sa SIEVE eviction algorithm (NSDI 2024), sumusuporta sa `no_std` at `alloc`.

Naglalagay ng isang slot array sa loob para sa key, value, timbang, access marker, at queue link, kasama ang `HashTable<u32>` ng [hashbrown](https://crates.io/crates/hashbrown) at `IHasher` ng [ihash](https://crates.io/crates/ihash) para sa slot indexing. Isang kopya lamang ng bawat key ang natatag; kapag hit ang pagbabasa, pinalilipan lang ang `visited` flag, hindi pinapaglipat ang linked list node; ang eviction cursor na `hand` ay pagsusuri mula pinakasikara patungo sa pinakabago, nagbibigay ng pangalawang oportunidad sa mga na-access na entry.

## Pagsusukat ng Performance

Ang benchmark environment ay Apple M2 Max, gamit ang `bench` config profile (optimization kapag on ang full linking), na kumpara sa doubly-linked list LRU na may iisang underlying hash table sa ilalim ng Zipf distribution (key space na 8x ang capacity, 200,000 operations).

- Capacity 4096, timbang ceiling 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), miss rate 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), miss rate 26.88%
  - Ratio ng oras: 1.00x, pagbaba ng miss rate ng 3.49 percentage points
- Capacity 16384, timbang ceiling 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), miss rate 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), miss rate 25.40%
  - Speedup ratio: 1.06x, pagbaba ng miss rate ng 0.98 percentage points

## mga Katangian

- Malupit na pananatili ng `len() <= max_entry()` at `weight() <= max_weight()` na dual invariants
- Ang construction ay tumatanggi sa zero limit at entry ceiling na lumalampas sa `u32::MAX`; ang pag-write o pag-update ay tumatanggi sa timbang na lumalampas sa `max_weight`, at hindi binabago ang existing cache state kapag nabigo
- Zero linked list rearrangement, zero additional heap allocation sa hit path; sumusuporta sa borrowed key queries
- Nagbibigay ng callback write interface na `insert_on_evict`, upang maiwasan ang pag-allocate ng `Vec` sa high-frequency eviction path
- Sumusuporta sa zero-weight entries, pa rin naman nakapagbigay sa entry ceiling
- Paggamit ng empty slot linked list para sa memory reuse; ang `shrink_to_fit` ay maaaring bumawi ng trailing empty slots at mag-compress ng index
- Purong safe Rust implementation, zero `unsafe`

## Demo ng Paggamit

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Tiyakin na ang page:1 ay na-access, upang bigyan ng pangalawang oportunidad sa eviction scan.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Pagkatapos i-insert ang page:4, lumalampas na ang kabuuang timbang sa ceiling (1200 > 1024), i-evict ang hindi na-access na page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Ang pag-write na lumalampas sa timbang ceiling ay tatanggi, at hindi babaguhin ang mga existing entry.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Paliwanag ng Interface

- `WSieve`: pangunahing cache body
  - Construction at state: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Query: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Write at delete: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: return result ng `insert`, kasama ang `replaced` at `evicted_li`
- `Iter`: iterator na naglilista ng mga resident entry mula pinakabago hanggang pinakasikara, hindi binabago ang access markers
- `Error`: error enum (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), nag-implement ng `Display` at `core::error::Error`
