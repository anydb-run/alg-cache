# heavy_keeper

Isang resident memory hot-key tracker para sa `no_std` environment na nagpapatupad ng HeavyKeeper exponential decay algorithm.

Inidudulot ang mga fingerprint at count sa isang fixed-size SoA bucket table, kasama ang bounded min-heap para i-maintain ang Top-K; ang pag-rekord ng cold key ay walang heap allocation.

Sinusuportahan ang pagpapabilis ng batch decay at batch estimation gamit ang [fearless_simd](https://crates.io/crates/fearless_simd); gumagamit ng [ihash](https://crates.io/crates/ihash) ang hash computation.

${ ./bench.md }

## Mga Katangian

- Fixed memory footprint: Ang bucket table ay naghihiwalay na naglalaman ng `fp_li` at `count_li`; ang table capacity at Top-K slots ay natutukoy sa panahon ng pagkakagawa
- Exponential decay: Kinakalkula ang decay probability gamit ang compile-time fixed-point lookup table; may built-in na deterministic na `xorshift64*` pseudo-random source; walang floating-point operations sa runtime
- Zero allocation para sa cold key: Ina-allocate lamang ang kopya ng key bytes kapag pumasok o pinalitan ang isang key sa bounded min-heap
- Portable vectorization: Nagsasagawa ng batch half-life decay at batch frequency estimation gamit ang `fearless_simd`; awtomatikong bumabalik sa scalar implementation kapag naka-off ang `std`
- Zero unsafe code: Isinulat sa pure safe Rust; awtomatikong i-clamp ang mga boundary parameters; hindi nagtutulak ng panic

## Paggamit na Demo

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

  // I-output ang fixed table capacity, heap threshold, at per-key estimated value
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Batch-estimate ng isang set ng precomputed hashes
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // I-output ang mga hot key ayon sa descending count value
  println!("top_li        : {:?}", tracker.top_li());

  // Isagawa ang global half-life at i-clear para muling gumamit
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Paliwanag ng Interface

- `HeavyKeeper::new(k, width, depth)`: Naggagawa ng tracker na may tinukoy na Top-K limit, bucket width, at row count; awtomatikong i-clamp ang width at row count, at i-round up ang width sa power of two
- `HeavyKeeper::with_k(k)`: Naggagawa ng tracker gamit ang default na L1-resident configuration
- `record(key)`: Kinakalkula ang hash at nagre-record ng isang paglitaw ng key; ibinabalik ang kasalukuyang estimated frequency
- `record_with_hash(hash, key)`: Nagre-record ng paglitaw ng key gamit ang precomputed hash; inia-access ang min-heap lamang kapag posibleng makapasok ang key sa Top-K
- `record_hash(hash)`: Ina-update lamang ang count sa bucket table; walang pag-a-access sa Top-K heap
- `estimate(key)`: Ibinabalik ang kasalukuyang estimated frequency ng key
- `estimate_hash(hash)`: Ibinabalik ang estimated frequency batay sa precomputed hash
- `estimate_batch(hash_li, out)`: Vectorized batch estimation ng hash frequencies sa common prefix range
- `decay_all()`: Gamit ang `fearless_simd`, i-right-shift at hatiin sa kalahati ang lahat ng bucket counts at Top-K counts, at alisin ang mga entry na naging zero
- `decay_all_scalar()`: Scalar reference implementation ng global half-life decay, para sa cross-validation
- `top_li()`: Ibinabalik ang slice ng mga hot key at kanilang counts, nakaayos sa descending estimated frequency
- `min_top_count()`: Ibinabalik ang minimum count ng punong min-heap; ibinabalik ang zero kapag hindi pa puno o zero ang limit
- `clear()`: Nililinis ang bucket table, Top-K, at state ng random source
- `memory_bytes()`: Ibinabalik ang fixed byte capacity ng bucket table at Top-K slots, hindi kasama ang variable-length byte content ng mga retained hot keys
