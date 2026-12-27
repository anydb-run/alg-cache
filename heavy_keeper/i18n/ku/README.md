# heavy_keeper

Şopandera mifteyên germ ên bîra herdemî ji bo jîngeha `no_std`, ku algorîtmaya kêmkirina eksponansiyel a HeavyKeeper pêk tîne.

Fingerprint û hejmaran di tabloya kovanan a SoA ya bi mezinahiya sabît de diparêze; bi komê herî biçûk ê bi sînor Top-K diparêze, nivîsandina mifteyên sar veqetandina komê ya sifir pêk tîne.

Bi [fearless_simd](https://crates.io/crates/fearless_simd) pêşxistina kêmkirina komî û texmînkirina komî piştgirî dike; hesabkirina hashê [ihash](https://crates.io/crates/ihash) bikar tîne.

${ ./bench.md }

## Taybetmendî

- Xerckirina bîrê ya sabît: tabloya kovanan `fp_li` û `count_li` bi awayekî veqetandî dihêle; kapasîteya tabloyê û cihên Top-K di dema afirandinê de tên diyarkirin
- Kêmkirina eksponansiyel: di dema derbirînê de bi tabloya xal-sabît îhtîmala kêmkirinê tê hesabkirin; çavkaniya tesadufî ya diyarkirî ya `xorshift64*` di hundir de heye; di dema xebitandinê de hesabkirina bi xal-veqetandî nabe
- Veqetandina sifir ji bo mifteyên sar: tenê dema mifteyek bikeve komê herî biçûk ê bi sînor an cihê wê biguherîne, kopiyek ji byteên mifteyê tê veqetandin
- Vectorîzasyona portabil: bi `fearless_simd` kêmkirina nîv-jiyanê ya komî û texmînkirina frekansê ya komî pêk tîne; dema `std` tê girtin, bi awayekî xweber vedigere pêkanîna skaler
- Sifir koda neewle: bi Rusta bi tevahî ewle hatiye nivîsandin; parametrên derveyî sînoran xweber tên sînordarkirin; panîk nayê kirin

## Nîşandana bikaranînê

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

  // Kapasîteya sabît a tabloyê, sînorê komê û nirxa texmînî ya mifteyekê derxe
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Komek hashên pêş-hesabkirî bi komî texmîn bike
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Mifteyên germ li gorî hejmaran bi rêza daketî derxe
  println!("top_li        : {:?}", tracker.top_li());

  // Nîv-jiyana giştî pêk bîne, paşê vala bike ji bo bikaranîna ji nû ve
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Şîroveya navgînên API-yê

- `HeavyKeeper::new(k, width, depth)`：Nûnerê bi sînorê jorînê Top-K-a diyarkirî, firehiya baldanê û hejmara rêzan diafirîne; firehî û hejmara rêzan bi xweber tên sînordarkirin, firehî jî bi jor ve tê nêzîkkirin heta hêza duyan
- `HeavyKeeper::with_k(k)`：Nûnerê bi konfigûrasyona xebitandina L1-a standard diafirîne
- `record(key)`：Hashê hesab dike û carekê xuyabûna mifteyê tomar dike, frekansa texmînkirî ya niha vedigere
- `record_with_hash(hash, key)`：Bi hashê pêş-hisabkirî xuyabûna mifteyê tomar dike; tenê dema ku dibe keveke Top-K-ê, gava herî biçûk tê têkiliyê
- `record_hash(hash)`：Tenê jimartinên tabloya baldanê nû dike, Top-K-ê destnaxwe
- `estimate(key)`：Frekansa texmînkirî ya niha ya mifteyê vedigere
- `estimate_hash(hash)`：Li gorî hashê pêş-hisabkirî frekansa texmînkirî vedigere
- `estimate_batch(hash_li, out)`：Bi awayê vektorî, frekansên hashan di qada pêşgirên hevpar de bi komî texmîn dike
- `decay_all()`：Bi `fearless_simd` jimartinên baldanê û Top-K-ê bi giştî nîv dike, û berhevokên bûyî sifir jî derdixe
- `decay_all_scalar()`：Pêkanîna referansê ya skaler ji bo nîv-temenê giştî, ji bo berawirdkirin û piştrastkirinê
- `top_li()`：Parçeya mifteyên germ û jimartinên wan vedigere ku li gorî frekansa texmînkirî bi rêza daketî hatine rêzkirin
- `min_top_count()`：Kêmasî jimartinê ya gava herî biçûk a tijî vedigere; heke tijî nebe an sînorê jorîn sifir be, sifir vedigere
- `clear()`：Tabloya baldanê, Top-K-ê û rewşa çavkaniya tesadufî vala dike
- `memory_bytes()`：Mîqdarê sabît ê bajaranê tabloya baldanê û cihên Top-K-ê vedigere; bajaranê dirêjahiya guhêrbar a mifteyên germ ên veqetandî nîne
