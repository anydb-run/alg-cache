# heavy_keeper

Tražilica vrućih ključeva s stalnom memorijom za okruženja `no_std`, koja implementira HeavyKeeperov algoritam eksponencijalnog opadanja.

Fingerprints i brojanja pohranjuju se u tablicu SoA fiksne veličine, uz ograničeni minimalni heap za održavanje Top-K-a, dok se hladni ključevi zapisuju uz nula dodjela na heapu.

Podržava ubrzanje grupnog opadanja i grupnog procjenjivanja putem [fearless_simd](https://crates.io/crates/fearless_simd), dok za izračunavanje hešova koristi [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Značajke

- Fiksna potrošnja memorije: tablica kanti odvajeno pohranjuje `fp_li` i `count_li`, a kapacitet tablice i Top-K utori određuju se pri izradi
- Eksponencijalno opadanje: vjerojatnost opadanja izračunava se tabličnim pretragama s fiksnim zarezom tijekom kompajliranja; ugrađeni deterministički pseudoslučajni izvor `xorshift64*` ne koristi operacije s pomičnim zarezom tijekom izvršavanja
- Nula dodjela za hladne ključeve: kopija bajtova ključa dodjeljuje se samo kada ključ uđe u ograničeni minimalni heap ili ga zamijeni
- Prijenosna vektorizacija: grupno opadanje na polovicu i grupno procjenjivanje učestalosti izvode se putem `fearless_simd`; kada je `std` onemogućen, automatski se prelazi na skalarnu implementaciju
- Nula nesigurnog koda: napisan isključivo sigurnim Rustom; parametri na granicama iznimki automatski se ograničavaju i ne izazivaju paniku

## Primjer uporabe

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

  // Ispis fiksne kapaciteta tablice, praga heapa i procijenjene vrijednosti pojedinačnog ključa
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Grupno procjenjivanje skupa unaprijed izračunanih hešova
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Ispis vrućih ključeva silaznim redoslijedom prema brojanju
  println!("top_li        : {:?}", tracker.top_li());

  // Grupno opadanje na polovicu i brisanje radi ponovne uporabe
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Opis sučelja

- `HeavyKeeper::new(k, width, depth)`: stvara tražilicu s zadanom gornjom granicom Top-K-a, širinom kanti i brojem redaka; širina i broj redaka automatski se ograničavaju, a širina se zaokružuje naviše na potenciju broja dva
- `HeavyKeeper::with_k(k)`: stvara tražilicu s zadanim Top-K-om i standardnom konfiguracijom zadržavanja L1
- `record(key)`: izračunava heš i bilježi jednu pojavu ključa te vraća trenutačnu procijenjenu učestalost
- `record_with_hash(hash, key)`: bilježi pojavu ključa pomoću unaprijed izračunanog heša te pristupa minimalnom heapu samo ako bi ključ mogao ući u Top-K
- `record_hash(hash)`: ažurira samo brojanja u tablici kanti, bez dodirivanja Top-K heapa
- `estimate(key)`: vraća trenutačnu procijenjenu učestalost ključa
- `estimate_hash(hash)`: vraća procijenjenu učestalost na temelju unaprijed izračunanog heša
- `estimate_batch(hash_li, out)`: vektorizirano grupno procjenjuje učestalosti hešova unutar raspona zajedničkih prefiksa
- `decay_all()`: pomoću `fearless_simd` grupno pomakne brojanja u kanti i Top-K-u za jednu poziciju udesno, čime ih prepolovljava, te uklanja stavke čija je vrijednost pala na nulu
- `decay_all_scalar()`: referentna skalarna implementacija grupnog opadanja na polovicu, namijenjena usporedbi i provjeri
- `top_li()`: vraća presjek vrućih ključeva i njihovih brojanja, poredanih silaznim redoslijedom prema procijenjenoj učestalosti
- `min_top_count()`: vraća najmanje brojanje u potpuno popunjenom minimalnom heapu; ako heap nije popunjen ili je gornja granica nula, vraća nulu
- `clear()`: briše tablicu kanti, Top-K i stanje pseudoslučajnog izvora
- `memory_bytes()`: vraća fiksni kapacitet u bajtovima tablice kanti i Top-K utora, ne uključujući varijabilni broj bajtova već zadržanih vrućih ključeva
