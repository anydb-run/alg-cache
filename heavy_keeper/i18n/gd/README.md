# heavy_keeper

Lorgaire eanchaichean teth le cuimhne cunbhalach airson àite-obrach `no_std`, a cur an gnìomh algairim dì-ghluasad easpantail HeavyKeeper.

A stòradh fingerphrinte is àireamhachdan ann an clàr slighean SoA de mheud seasmhach, a' cleachdadh còighear as lugha crìochail air Top-K a chumail, sgrìobhadh eanchaichean fuara le neoni sònrachadh còighear.

Taic le luadh sgeulachaidh le [fearless_simd](https://crates.io/crates/fearless_simd) airson dì-ghluasad buaidh is tuairmseachadh buaidh, a' cleachdadh [ihash](https://crates.io/crates/ihash) airson àireamhachadh haise.

${ ./bench.md }

## Feartan

- Tomhas cuimhne seasmhach: a stòradh sgarraichte clàr-slighean a rèir `fp_li` is `count_li`, comas a' chlàir is slocan Top-K air an dearbhadh aig cruthachadh
- Dì-ghluasad easpantail: coltas dì-ghluasad air a àireamhachadh le clàr-lèirmhinn puing-seamhaidh aig ùine cruinneachaidh, stòr mì-rèidh ghoibhreannach `xorshift64*` deimhinneach a-staigh, gun obrachadh float aig ùine ruith
- Eanchaich fuara gun sònrachadh: a sònrachadh eadar-dhealaichte eanchaich a-mhàin nuair a thig an eanchaich a-steach no a dh'ath-luaidheas fear eile san chòighear as lugha crìochail
- Beactachadh aotrom: dì-ghluasad leth-bheatha buaidh is tuairmseachadh tricead buaidh le `fearless_simd`, tilleadh gu cruth sgalar gu fèin-ghluasad nuair a tha `std` air a dhùnadh
- Gun chòd neo-shàbhailte: Rust sàbhailt pur, paramadair còrn-àbhaisteach air an cur fo smachd gu fèin-ghluasad, gun phànic

## Dànachd chleachdaidh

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

  // A sgeulachd comas slighe seasmhach, ìre còighear is luach tuairmseachaidh aon-eanchaich
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Tuairmseachadh buaidh air seata haisean ro-àireamhach
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // A sgeulachd eanchaichean teth a' dol sìos a rèir luach àireamhachaidh
  println!("top_li        : {:?}", tracker.top_li());

  // Dì-ghluasad leth-bheatha iomlan agus glanadh airson ath-chleachdadh
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Mìneachadh eanchaich

- `HeavyKeeper::new(k, width, depth)`: a chruthachadh lorgaire le crìch Top-K, leud slighe is àireamh sreathan sònraichte; leud is àireamh sreathan air an cur fo smachd gu fèin-ghluasad, leud air a chruinneachadh suas gu cumhachd de dhà
- `HeavyKeeper::with_k(k)`: a chruthachadh lorgaire le suidheachadh cunbhalach L1 àbhaisteach
- `record(key)`: àireamhachadh haise is a stòradh aon eanchaich a' nochdadh, a tilleadh tricead tuairmseachaidh làithreach
- `record_with_hash(hash, key)`: a stòradh eanchaich a' nochdadh le haise ro-àireamhach, a' cur a-steach don chòighear as lugha a-mhàin nuair 's e Top-K a ghabhail e
- `record_hash(hash)`: a nuadhachadh àireamhachd clàir-slighean a-mhàin, gun bhuaidh a chur air còighear Top-K
- `estimate(key)`: a tilleadh tricead tuairmseachaidh làithreach an eanchaich
- `estimate_hash(hash)`: a tilleadh tricead tuairmseachaidh a rèir haise ro-àireamhach
- `estimate_batch(hash_li, out)`: tuairmseachadh tricead haisean buaidh beactaichte taobh a-staigh raon ro-mhìneachaidh coitcheann
- `decay_all()`: a chur àireamhachdan slighean is àireamhachdan Top-K a' gluasad dheas le leth, agus a toirt air falbh earrannan a' dol gu neoni, le `fearless_simd`
- `decay_all_scalar()`: dì-ghluasad leth-bheatha iomlan cruth iomraidh sgalar, airson dearbhadh an aghaidh
- `top_li()`: a tilleadh slise eanchaichean teth air an càradh sìos a rèir tricead tuairmseachaidh is àireamhachdan
- `min_top_count()`: a tilleadh ìre as ìsle a' chòighear as lugha nuair 's e làn a th' ann, neoni ma chan e làn no ma tha a' chrìch neoni
- `clear()`: a ghlanadh clàr-slighean, Top-K is staid stòr-fhiosrachaidh
- `memory_bytes()`: a tilleadh comas bytes seasmhach clàr-slighean is slocan Top-K, gun a bhith a' gabhail a-steach susbaint bytes-eadar-dhealaichte nan eanchaichean teth air an glèidheadh
