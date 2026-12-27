# heavy_keeper

Fasthlykkjufylgjandi í fastri minni fyrir `no_std`-umhverfi, innleiðir veldisföllunaraðferð HeavyKeeper.

Geymir fingurmerki og teljingar í SoA-hólfatalu með föstu stærð; heldur Top-K með takmörkuðu lágmarkshöggi; köld lykkil skrifuð með núllúthlutun í höggi.

Styður hraðun á hópfallsni og hópáætlan með [fearless_simd](https://crates.io/crates/fearless_simd); háshtaliting notar [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Eiginleikar

- Föst minnisnotkun: Hólfatalan geymir `fp_li` og `count_li` aðskilin; stærð töflunnar og Top-K-ræsum eru ákvarðaðar við stofnun
- Veldisföllun: Föllunarlíkindi reiknuð með fasta-punkta leitarborði á þýðitíma; innbyggð ákveðin `xorshift64*`-gervihandah
- Kaldir lyklar – engin útháttun: Bytufjarni lyklans er aðeins úthætt þegar lykill kemur inn í takmarkaðan lágmarkshóf eða skiptir út í hann
- Flytjanleg vektorvæðing: Batch halflífsörnæmka og batch tíðniútreikning með `fearless_simd`; ef `std` er slökkt sjálfvirkt fallbót í skalarágreiðslu
- Enginn óöruggur kóði: Hreint öruggt Rust, óvenjuleg mörkargildi sjálfvirk skorðað, engin ofbrot

## Notendadæmi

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

  // Útskrifar fastu borðgetu, hófþröskulð og einlyklaáætlan
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Batch-útreikna tíðni hóps fyrirhandreiknaðra heimsókna
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Útskrifa hitalykla í minnka röð eftir telgjáða
  println!("top_li        : {:?}", tracker.top_li());

  // Örnæmka allt með halflífi og hreinsa til endurnotkunar
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Gímlýsing

- `HeavyKeeper::new(k, width, depth)`: Búa til talsgæju með skilgreindri Top-K hámarki, bollbreidd og línumfjölda; bollbreidd og línumfjöldi sjálfvirk skorðað, bollbreidd skoruð upp í tvinntölu
- `HeavyKeeper::with_k(k)`: Búa til talsgæju með sjálfgefinni L1-dvelskipan
- `record(key)`: Reikna heimsókn og skrá lyklaútgáfu, skila núverandi tíðniáætlan
- `record_with_hash(hash, key)`: Nota fyrirhandreiknaða heimsókn til að skrá lyklaútgáfu, aðeins aðgögn að lágmarkshófi ef lykillinn gæti komið inn í Top-K
- `record_hash(hash)`: Aðeins uppfæra bollatalgjáða, snerti ekki Top-K hóf
- `estimate(key)`: Skila núverandi tíðniáætlan lyklans
- `estimate_hash(hash)`: Skila tíðniáætlan með fyrirhandreiknaðri heimsókn
- `estimate_batch(hash_li, out)`: Vektorvæð batch-tíðniútreikninga fyrir heimsóknir innan sameiginlegs frumstafns
- `decay_all()`: Nota `fearless_simd` til að hliðskruna bollatalgjáða og Top-K talgjáða niður (halflíf) og fjarlægja núllgjáða
- `decay_all_scalar()`: Skalarágreiðsla heildarhalflífsörnæmkunnar, notuð til skilgreiningarstaðfestingar
- `top_li()`: Skila hitalyklasniði og telgjáðum raðaðri í minnka tíðniáætlunaröð
- `min_top_count()`: Skila lægsta talgjáða í fullu lágmarkshófi, skila núlli ef hófið er ófullt eða hámarkið er núll
- `clear()`: Hreina bollatöflu, Top-K og tilviljunargeniskilyrði
- `memory_bytes()`: Skila fastu bytugetu bollatöflunnar og Top-K slóðanna, án breytanlegrar langra bytufjarna hitalykla
