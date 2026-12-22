# heavy_keeper

An in-memory hot key tracker for `no_std` environments, implementing the HeavyKeeper exponential decay algorithm.

Stores fingerprints and counts in a fixed-size SoA bucket table, with a bounded min-heap maintaining Top-K; cold-key writes incur zero heap allocation.

Supports batch decay and batch estimation accelerated via [fearless_simd](https://crates.io/crates/fearless_simd); hash computation uses [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Features

- Fixed memory footprint: the bucket table stores `fp_li` and `count_li` separately, and table capacity and Top-K slots are determined at creation
- Exponential decay: compile-time fixed-point lookup table computes decay probability, with a built-in deterministic `xorshift64*` pseudorandom source and no floating-point operations at runtime
- Cold-key zero allocation: key byte copies are allocated only when a key enters or replaces an entry in the bounded min-heap
- Portable vectorization: performs batch half-life decay and batch frequency estimation via `fearless_simd`, automatically falling back to the scalar implementation when `std` is disabled
- No unsafe code: written in pure safe Rust, out-of-range boundary parameters are automatically clamped, and no panics are triggered

## Usage Example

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

  // Output fixed table capacity, heap threshold, and single-key estimate
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Batch estimate a set of precomputed hashes
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Output hot keys in descending order of count
  println!("top_li        : {:?}", tracker.top_li());

  // Halve everything and clear for reuse
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## API Description

- `HeavyKeeper::new(k, width, depth)`: creates a tracker with the specified Top-K limit, bucket width, and row count; width and row count are automatically clamped, and width is rounded up to a power of two
- `HeavyKeeper::with_k(k)`: creates a tracker using the default L1-resident configuration
- `record(key)`: computes the hash and records one key occurrence, returning the current estimated frequency
- `record_with_hash(hash, key)`: records key occurrence using a precomputed hash, accessing the min-heap only when it may enter Top-K
- `record_hash(hash)`: updates only bucket table counts and does not touch the Top-K heap
- `estimate(key)`: returns the key's current estimated frequency
- `estimate_hash(hash)`: returns the estimated frequency by precomputed hash
- `estimate_batch(hash_li, out)`: vectorized batch estimation of hash frequencies within the common prefix range
- `decay_all()`: uses `fearless_simd` to shift all bucket counts and Top-K counts right by one to halve them, and removes entries that become zero
- `decay_all_scalar()`: overall half-decay of the scalar reference implementation, used for cross-validation
- `top_li()`: returns a slice of hot keys and counts sorted by estimated frequency in descending order
- `min_top_count()`: returns the minimum count of a full min-heap; returns zero when not full or when the limit is zero
- `clear()`: clears the bucket table, Top-K, and random source state
- `memory_bytes()`: returns the fixed byte capacity of the bucket table and Top-K slots, excluding the variable-length byte contents of retained hot keys
