# tinylfu

Filtri i hyrjes së frekuencës TinyLFU me memorie konstante, i bazuar në skicën Count-Min, filtrin Bloom kujdestar dhe rënien periodike me gjysmëzimi, ndërpret trafikin e skanimit njëherësh me koste shumë të ulët memorie dhe rrit shkallën e goditjes së kaches.

Mbështet ekzekutimin në mjedise pa bibliotekë standarde; gjysmëzimi i rënies dhe zerozimi përspehtohen me udhëzime vektoriale nga [fearless_simd](https://crates.io/crates/fearless_simd), hash-i i çelët i kythëzave ofrohet nga [ihash](https://crates.io/crates/ihash); zero kod i padenjtë përgjatë gjithë procesit.

${ ./bench.md }

## Demonstrim përdorimi

```rust
use tinylfu::TinyLfu;

fn main() {
  // Njehson filtrin sipas rreth 1024 elementesh aktive.
  let mut filter = TinyLfu::new(1024);

  // Regjistron kythëzat e neta disa herë, kythëzat e ftohta një herë.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Kërkon vlerësimin e frekuencës për një element.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Admetohet vetëm nëse frekuenca e kandidatit është rreptësisht më e lartë se e elementit të përjashtuar.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Regjistrim dhe kërkesë në batch për kythëza të parahashtuara.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Gjysmon skicën me udhëzime vektoriale dhe e pastron filtrin kujdestar.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Përshkrimi i ndërfaqes

- `TinyLfu::new`: Derivon automatikisht gjerësinë e skicës, gjerësinë e bitave të kujdestarit dhe pragun e gjysmëzimit sipas madhësisë së parashikuar të kythëzave të neta.
- `TinyLfu::with_params`: Specifikon ekspliktisht gjerësinë e skicës, gjerësinë e bitave të kujdestarit dhe pragun e rënies; rrumbullakos automatikisht lartë te fuqia më e afërt e dyshit dhe trajton me siguri vlerat zero ose parameteret shumë të vogla; kur gjerësia e bitave të kujdestarit është zero, anashkalohet filtrimi me kujdestar, kur pragu është zero, çaktivizohet gjysmëzimi automatik.
- `record_hash`, `record_key`: Regjistron një akses të vetëm dhe kthen vlerësimin aktual të frekuencës pas saturimit.
- `record_batch`: Regjistron në batch kythëza të parahashtuara; në intervalet ku s'aktivizohet dritarja e rënies, ndjek shtegun e shpejtë me ndërthurje.
- `estimate_hash`, `estimate_key`: Kërkon vlerësimin aktual të frekuencës për një element.
- `estimate_batch`: Kërkon në batch me ndërthurje vlerësimet e frekuencës për paraqartet e mbivendosura të dy fiseve.
- `admit_hash`, `admit_key`: Kthen të vërtetë kur frekuenca e kandidatit është rreptësisht më e lartë se e elementit të përjashtuar.
- `reset`: Përdor udhëzime vektoriale për të gjysmuar numëruesit e skicës, e zeron filtrin kujdestar dhe gjysmon numërimin e mostrave.
- `clear`: E zeron skicën, filtrin kujdestar dhe numërimin e mostrave.
- `memory_bytes`: Kthen numrin e bajteve në memorinë e shtyllës të zëna nga skica dhe buferi i kujdestarit.

## Pika kryesore të projektit

- Numërimi i frekuencës përdor numërues saturues me katër bite, me kufi fiks në pesëmbëdhjetë, për të parandaluar monopolizimin gjatëafatshëm nga kythëzat e neta dhe për të ruajtur zënim shumë të vogël memorie.
- Në çdo bllok me tetë bajte janë mbushur katër rreshta numëruesish; kërkesa dhe përditësimi i vetëm bien brenda të njëjtës rresht kache, ndërsa jashtë shfaqet si rrjetë e vazhdueshme bajtesh për t'u përshtatur me gjysmëzimin vektorial.
- Filtri kujdestar ndalon kythëzat që shfaqen për herë të parë, duke penguar që të dhënat e skanimit njëherësh të kontejne skicën kryesore; gjatë gjysmëzimit zerozohet sinkron.
- Karakteristika `std` është e aktivizuar me default për të zbuluar dinamikeksetit udhëzimeve vektoriale; kur karakteristikat default janë çaktivizuar, rikthehet në shteg skalar të pastër dhe të sigurt, i plotësisht i përshtatshëm për mjedise pa bibliotekë standarde.
