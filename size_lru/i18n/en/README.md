# size_lru

Cache variable-length objects within a byte budget. LHD evicts entries with lower expected hits per byte first, based on recent access intervals and historical hit patterns.

Object storage can use it to cache metadata or hot shards. Cache keys should include the object version and shard position to avoid reading stale content after an overwrite.

## Usage

See [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs) for the complete runnable code.

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Read the value about to be evicted before eviction
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("evicting key={key} val={val}");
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

  // Write one more entry to trigger eviction
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Size Parameter

The `size` argument of `set` is the byte count of the value itself. The cache automatically adds a fixed `ENTRY_OVERHEAD` (96 bytes) to each record and includes it in the budget.

A single record that exceeds the budget including overhead is not written. If the key already exists, the old entry is removed and the callback is triggered.

The budget only constrains the total accounted size of entries. Container reserved space, statistics tables, and unreported heap allocations affect actual memory usage. When caching large objects, charge per shard to avoid truncating lengths that exceed the `u32` range.

## Eviction Callback

`OnRm` fires before removal or eviction. Read the value with `cache.peek(key)`. The callback receives only a read-only cache reference and cannot mutate cache state. An overwrite that fits within the budget does not trigger the callback.

When no callback is needed, use `Lhd::new(max)`. The default callback `NoOnRm` performs no extra action.

## API

- `Lhd::new(max)`: creates a cache with the specified byte budget.
- `Lhd::with_on_rm(max, on_rm)`: creates a cache with a removal callback.
- `get(&mut self, key)`: reads the value and updates hit statistics.
- `peek(&self, key)`: reads the value without updating hit statistics.
- `set(&mut self, key, val, size)`: writes or updates an entry, evicting if the budget is exceeded.
- `rm(&mut self, key)`: removes an entry by key.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Inspect or dynamically adjust the byte budget (on shrink, immediately evict via LHD and fire `OnRm`), and check entry count and emptiness.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Cross-platform idle-memory sampling (Linux combines cgroup v2 with `/proc/meminfo`; macOS reads `host_statistics64`) and an adaptive resizing controller with upper/lower-bound clamping, per-shard equal distribution, and hysteresis-based debouncing.
- `SizeLru`: a general cache trait, implemented by both `Lhd` and `NoCache`.
- `NoCache`: a no-op cache, useful for disabling the cache in generic code or serving as a baseline.
- `ENTRY_OVERHEAD`: the fixed overhead constant per record.

## Design

- Hot metadata is kept separate from cold payloads. During sampling-based eviction, only a 16-byte-per-entry metadata array is scanned, reducing cache-line misses.
- The index packs a 32-bit hash and a 32-bit slot into a single `u64`. Keys are stored only in the payload, avoiding redundant clones. Linear probing with backward-shift deletion prevents tombstone accumulation.
- The payload stores the key's hash value, so evicting or moving tail entries does not require re-scanning the object path.
- On cold start, a shared read-only density table is used. Hit, eviction, and density arrays for each age class are allocated on demand. Periodic decay processes only enabled classes.
- Small caches scan candidates in order. Larger caches sample randomly. Both stop at zero density or after comparing at most 256 entries. An entry being enlarged is excluded from eviction while space is reclaimed.

## Complexity

When the hash distribution is uniform and key lengths are fixed, the expected time for lookups and deletions is O(1). A write that evicts e entries has expected amortized time O(1 + e). Long keys also incur hashing and comparison costs. Callbacks, destructors, and periodic statistics updates also affect per-operation latency.

Contiguous arrays and index allocations scale proportionally with the historical peak entry count. Capacity is retained after deletion. Each statistics array occupies 16 KiB. With all arrays enabled, the total per instance is 672 KiB.

Uses [fastrand](https://crates.io/crates/fastrand) for sampling and [ihash](https://crates.io/crates/ihash) for hashing.

## Background

In 1966, László Bélády proposed the optimal cache eviction policy MIN/OPT: evict the entry whose next access is farthest in the future. This policy requires foreknowledge of future requests and cannot be directly implemented.

In 2018, Nathan Beckmann et al. published [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) at NSDI, modeling cache eviction as an optimization problem that maximizes the number of hits under a fixed memory budget. It estimates expected hits from historical access patterns, divides by entry size to obtain hit density, and selects the eviction target accordingly.
