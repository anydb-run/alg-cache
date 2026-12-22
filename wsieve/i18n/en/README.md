# wsieve

A compact dual-limit (entry count and total weight) cache library based on the SIEVE eviction algorithm (NSDI 2024), supporting `no_std` and `alloc`.

Internally uses a single slot array to store keys, values, weights, visited flags, and queue links, with [hashbrown](https://crates.io/crates/hashbrown)'s `HashTable<u32>` and [ihash](https://crates.io/crates/ihash)'s `IHasher` indexing the slots. Each key is stored only once; a read hit only sets `visited` without moving list nodes; the eviction cursor `hand` scans from the oldest end to the newest, giving visited entries a second chance.

## Performance Benchmarks

Benchmark environment: Apple M2 Max, using the `bench` profile (with full link-time optimization enabled), comparing against a doubly linked list LRU on the same underlying hash table under a Zipf distribution (key space eight times the capacity, 200,000 operations).

- Capacity 4096, weight limit 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), miss rate 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), miss rate 26.88%
  - Time ratio: 1.00x, miss rate reduced by 3.49 percentage points
- Capacity 16384, weight limit 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), miss rate 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), miss rate 25.40%
  - Speedup: 1.06x, miss rate reduced by 0.98 percentage points

## Features

- Strictly maintains the dual invariants `len() <= max_entry()` and `weight() <= max_weight()`
- Construction rejects zero limits and entry limits above `u32::MAX`; insertion or update rejects weights above `max_weight`, and on failure does not modify existing cache state
- The hit path performs zero list reordering and zero extra heap allocation; supports borrowed-key lookup
- Provides a callback insertion API `insert_on_evict` to avoid allocating a `Vec` on the hot eviction path
- Supports zero-weight entries, which are still subject to the entry limit
- Reuses memory via a free-slot linked list; `shrink_to_fit` reclaims trailing empty slots and compacts the index
- Pure safe Rust implementation with zero `unsafe`

## Usage Demo

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Mark page:1 as visited so eviction scanning gives it a second chance.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // After inserting page:4, total weight exceeds the limit (1200 > 1024), evicting unvisited page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // A write exceeding the weight limit is rejected without changing existing entries.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## API Reference

- `WSieve`: the cache type
  - Construction and state: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Lookup: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Insertion and removal: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: the return result of `insert`, containing `replaced` and `evicted_li`
- `Iter`: an iterator over resident entries in newest-to-oldest order that does not modify visited flags
- `Error`: error enum (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`) implementing `Display` and `core::error::Error`
