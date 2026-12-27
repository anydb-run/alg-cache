# heavy_keeper

`no_std` አካባቢ ለሆነ resident memory ሙቅ ቁልፍ መከታተኛ፣ HeavyKeeper ኤክስፖንሜንታል decay ፌገር ይገጥማል።

SoA bucket table በቋሚ መጠን fingerprint እና count ያቆይባል፣ bounded min-heap በመጠቀም Top-K ይጠብቃል፣ cold key ግብያቸው zero heap allocation ነው።

[fearless_simd](https://crates.io/crates/fearless_simd) በመጠቀም batch decay እና batch estimation ያፋጠናል፣ hash ስሌት [ihash](https://crates.io/crates/ihash) ይጠቀማል።

${ ./bench.md }

## ባህሪያት

- ቋሚ memory ግዕደ፦ bucket table `fp_li` እና `count_li` በተለየ መልኩ ይቀመጣል፣ table capacity እና Top-K slot በፍጠር ጊዜ ይወሰናሉ
- ኤክስፖንሜንታል decay፦ compile-time fixed-point lookup table ለ decay probability ስሌት፣ ውስጣዊ deterministic `xorshift64*` pseudo-random source፣ runtime ውስጥ floating-point operation የለም
- Cold key zero allocation፦ key bounded min-heap ውስጥ ሲገባ ወይም ሲተካ key byte copy ብቻ ይዋጣል
- Portable SIMD፦ `fearless_simd` በመጠቀም batch half-life decay እና batch frequency estimation ይፈጸማል፣ `std` ሲጥፋ በራስ-ራስ scalar implementation ወደፊት ይመለሳል
- Zero unsafe code፦ pure safe Rust ብቻ ገጽቷል፣ boundary parameter በራስ-ራስ clamps፣ panic አይፍጠርም

## መጠቀም አሳሪ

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

  // ቋሚ table capacity፣ heap threshold እና single key estimate value ያመነጫል
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // pre-computed hash ስብስብን batch estimate ያደርጋል
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // hot key ዎችን በ count value ቅናሽ ቅደም ተከተል ያመነጫል
  println!("top_li        : {:?}", tracker.top_li());

  // ንቁ half-life decay አድርጎ clear for reuse
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Interface መግለጫ

- `HeavyKeeper::new(k, width, depth)`፦ የተወሰነ Top-K ceiling፣ bucket width እና row count ያለው tracker ይፈጠራል፤ width እና row count በራስ-ራስ clamps፣ width ከፍተኛ 2ፎ power ወደፊት ይወሰዳል
- `HeavyKeeper::with_k(k)`፦ default L1 resident configuration በመጠቀም tracker ይፈጠራል
- `record(key)`፦ hash ያሰላል እና key ግብያቸውን ይመዘገባል፣ በአሁኑኛ estimate frequency ይመልሳል
- `record_with_hash(hash, key)`፦ pre-computed hash በመጠቀም key ግብያቸውን ይመዘገባል፣ Top-K ውስጥ ሊገባ የሚችለው ጊዜ ብቻ min-heap ይደረሰዋል
- `record_hash(hash)`፦ bucket table count ብቻ ያዘምናል፣ Top-K heap አይነካም
- `estimate(key)`፦ key ን በአሁኑኛ estimate frequency ይመልሳል
- `estimate_hash(hash)`፦ pre-computed hash ላይ የተመሰረተ estimate frequency ይመልሳል
- `estimate_batch(hash_li, out)`፦ SIMD batch estimate ለ common prefix range ውስጥ ያለው hash frequency
- `decay_all()`፦ `fearless_simd` በመጠቀም bucket count እና Top-K count ንቁ right-shift halving ያደርጋል፣ zero ወደ ደረሱት entries ያስወግዳል
- `decay_all_scalar()`፦ scalar reference implementation ሙሉ half-life፣ cross-check verification ለጥቀም
- `top_li()`፦ በ estimate frequency ቅናሽ ቅደም ተከተል የተቀመጡ hot key slice እና count ይመልሳል
- `min_top_count()`፦ ሙሉ min-heap ውስጥ ያለውን ዝቅተኛ count ይመልሳል፣ ያልተሞላ ወይም ceiling በዜሮ ሲሆን ዜሮ ይመልሳል
- `clear()`፦ bucket table፣ Top-K እና random source state ንቁ ይታጥሳል
- `memory_bytes()`፦ bucket table እና Top-K slot ቋሚ byte capacity ይመልሳል፣ የተጠበቁ hot key ተለዋዋጭ-ቁመት byte contents አያካትትም
