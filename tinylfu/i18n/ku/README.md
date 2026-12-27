# tinylfu

Fîltreyê pejirandina frekansê ya TinyLFU ya bi bîranîna domandî, bingeha wê Count-Min Sketch, Fîltreyê Bloom ê Watcher û kêmasîna nîmkirinê ya perîyodîk e; bi lêçûna bîranînê ya pir nizm rêya scan-ê yekcar digire, rêjeya xweya cache bilind dike.

Piştgirîya hawîrdorên no_std dike; kêmasîna nîmkirinê û paqijkirin bi rêzimanên vektorî yên [fearless_simd](https://crates.io/crates/fearless_simd) leztî dibin, hash-a sereke ya kîjan bi [ihash](https://crates.io/crates/ihash) tê peyda kirin, bi tevahî bê kodê neewle.

${ ./bench.md }

## Demoyê bikaranînê

```rust
use tinylfu::TinyLfu;

fn main() {
  // Bi nêzîkî 1024 elementên çalak fîltre dest pê dike.
  let mut filter = TinyLfu::new(1024);

  // Kîjanên germ carinan têne qeydkirin, kîjanên sar tenê carekê.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Texmîna frekansê ya tenê yek kîjanê.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Tenê dema frekansa kandiya nû ji ya elementa derbasbûyî bi qasî bilindtir be, tê pejirandin.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Qeydkirina komî û pirsandina komî ya kîjanên pêş-hash-kirî.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Bi rêzimanên vektorî sketch nîv dike û fîltreyê Watcher paqij dike.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Ravekirina rûberê (interface)

- `TinyLfu::new`: Pîvana sketch, pîvana Watcher û astê nîmkirinê li gorî mezinahiya texmînkirî ya kîjanên germ xweber derdixe.
- `TinyLfu::with_params`: Pîvana sketch, pîvana Watcher û astê kêmasînê bi awayekî veşartî diyar dike; xweber bi hêza duyan ve jor dike û parametreya sifir an pir biçûk bi ewlehî bi hev re dike; dema pîvana Watcher sifir be, fîltrekirina Watcher tê derbas kirin, dema ast sifir be, nîmkirina xweber tê girtin.
- `record_hash`, `record_key`: Yek sekinandina çalakiyê qeyd dike û texmîna frekansê ya niha piştî saturasyonê vedigere.
- `record_batch`: Bi koma kîjanên pêş-hash-kirî qeyd dike; di navberên ku pencera kêmasînê nayê çalakirin de rêya bilez a têkiltî digire.
- `estimate_hash`, `estimate_key`: Texmîna frekansê ya niha ya tenê yek kîjanê dipirse.
- `estimate_batch`: Bi awayê têkiltî texmîna frekansê ya prefix-a li hev dihatin a du slicer bi koma dipirse.
- `admit_hash`, `admit_key`: Dema frekansa kandiya nû ji ya elementa derbasbûyî bi qasî bilindtir be, rast vedigere.
- `reset`: Bi rêzimanên vektorî hejmarbarên sketch bi awayekî yeksan nîv dike, fîltreyê Watcher sifir dike û hejmara nimûneyan nîv dike.
- `clear`: Sketch, fîltreyê Watcher û hejmara nimûneyan sifir dike.
- `memory_bytes`: Hejmara baytan a bîranîna heap ya ji bo bufferên sketch û Watcher vedigere.

## Xalên sereke yên dizaynê

- Hejmarbûna frekansê hejmarbarên saturasyonê yên çar-bit bikar tîne; sînûser bi domahî 15 e, da ku kîjanên germ carnan destxwebûnê bi domdarî negirînin û bîranîna pir biçûk biparêzin.
- Di nav her xaka 8-bayan de çar rê hejmarbar têne paketkirin; texmîn û nûvekirina yekcarê di heman rêyê cache de diqewime, di heman demê de wek rêya baytan ya domandî derdikeve da ku bi nîmkirina vektorî re hevbêje.
- Fîltreyê Watcher kîjanên ku carê pêşîn xuya dibin digire, da ku daneya scan-ê yekcar sketch-a sereke belav neke; dema nîmkirinê bi hev re sifir dike.
- Bi awayê berdest taybetmendiya `std` vekirî ye da ku rêzimanên vektorî bi awayê dinhev re derxînin; dema taybetmendiya berdestê tê girtin, rêya xalî (scalar) ya ewleh a saf tê bikaranîn, bi temamî bi hawîrdorên bê-standard-library re hevgirêdayî ye.
