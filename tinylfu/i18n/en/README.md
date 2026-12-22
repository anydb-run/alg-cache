# tinylfu

A fixed-memory TinyLFU frequency admission filter built on a Count-Min Sketch, a gatekeeper Bloom filter, and periodic halving decay. Intercepts single-scan traffic at negligible memory overhead to improve cache hit rate.

Supports no_std environments. Halving decay and clearing are accelerated by [fearless_simd](https://crates.io/crates/fearless_simd) vector instructions; raw key hashing is provided by [ihash](https://crates.io/crates/ihash). Entirely free of unsafe code.

${ ./bench.md }

## Usage

```rust
use tinylfu::TinyLfu;

fn main() {
  // Initialize the filter for approximately 1024 active items.
  let mut filter = TinyLfu::new(1024);

  // Record hot keys multiple times; record cold keys once.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Query the frequency estimate for a single item.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Admit only when the candidate frequency is strictly higher than the evicted item.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Batch-record and batch-query pre-hashed keys.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Halve the sketch and clear the gatekeeper filter via vector instructions.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## API

- `TinyLfu::new`: Automatically derives the sketch width, gatekeeper bit width, and halving threshold from the expected hot-key scale.
- `TinyLfu::with_params`: Explicitly specifies the sketch width, gatekeeper bit width, and decay threshold. Values are automatically rounded up to the next power of two, with zero and extremely small parameters handled safely. A zero gatekeeper bit width skips the gatekeeper filter; a zero threshold disables automatic halving.
- `record_hash`, `record_key`: Record a single access and return the current frequency estimate after saturation.
- `record_batch`: Batch-record pre-hashed keys, taking the interleaved fast path within ranges that do not trigger a decay window.
- `estimate_hash`, `estimate_key`: Query the current frequency estimate for a single item.
- `estimate_batch`: Batch-query frequency estimates for the overlapping prefix of two slices in an interleaved manner.
- `admit_hash`, `admit_key`: Return true when the candidate frequency is strictly higher than the evicted item.
- `reset`: Halves all sketch counters uniformly using vector instructions, clears the gatekeeper filter, and halves the sampling counter.
- `clear`: Zeros out the sketch, gatekeeper filter, and sampling counter.
- `memory_bytes`: Returns the number of heap-allocated bytes occupied by the sketch and gatekeeper buffers.

## Design Notes

- Frequency counts use 4-bit saturating counters with a fixed upper bound of fifteen, preventing hot keys from monopolizing the sketch indefinitely while keeping memory footprint minimal.
- Each 8-byte block packs four counter lanes so that a single query or update stays within one cache line, while exposing a contiguous byte array externally to facilitate vectorized halving.
- The gatekeeper filter intercepts first-seen keys, preventing one-pass scan data from polluting the main sketch. It is cleared in sync with each halving.
- The `std` feature is enabled by default to dynamically probe the available vector instruction set. Disabling default features falls back to a pure safe scalar path, maintaining full no_std compatibility.
