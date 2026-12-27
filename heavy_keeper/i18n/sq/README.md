# heavy_keeper

Gjurmues i përhershëm në memorie për çelësat e nxehtë, i orientuar për mjediset `no_std`, që implementon algoritmin e zbehjes eksponenciale HeavyKeeper.

Ruajnë gjurmët dhe numërimet në një tabelë SoA me kovë me madhësi fikse; bashkë me një grumbull minimal me kufi, ruajnë Top-K-në, ndërsa shkrimet e çelësave të ftohtë bëhen me alokim zero në grumbull.

Mbështet përshpejtimin e zbehjes dhe vlerësimit në grupe përmes [fearless_simd](https://crates.io/crates/fearless_simd); llogaritja e hekshej përdor [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Karakteristikat

- Përdorim fikse i memories: tabela e kovave i ruan `fp_li` dhe `count_li` veçmas; kapaciteti i tabelës dhe vendet e Top-K-së përcaktohen gjatë krijimit
- Zbehje eksponenciale: gjatë kompilimit llogaritet me tabelë pikë fikse probabiliteti i zbehjes; përdor burim deterministik të integruar pseudo-rastësor `xorshift64*` dhe, gjatë ekzekutimit, nuk përdor operacione me pikë lundruese
- Zero alokime për çelësat e ftohtë: kopjet e baitëve të çelësave alokohen vetëm kur një çelës hyn ose zëvendëson një element në grumbullin minimal me kufi
- Vektorizim i portueshëm: përmes `fearless_simd` kryen zbehje në grupe me gjysmëjetë dhe vlerësim në grupe të frekuencave; kur `std` është çaktivizuar, kthehet automatikisht te implementimi skalar
- Zero kod i pasigurt: shkruar plotësisht me Rust të sigurt; parametrat në kufijtë e përjashtimeve kufizohen automatikisht dhe nuk shkaktojnë panik

## Shembull përdorimi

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

  // Shfaq kapacitetin e tabelës fikse, pragun e grumbullit dhe vlerën e vlerësimit për një çelës
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Vlerëson në grup një bashkësi hekshej të parallogaritura
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Shfaq çelësat e nxehtë sipas numërimit, nga më i larti te më i ulëti
  println!("top_li        : {:?}", tracker.top_li());

  // Kryen gjysmëjetën e përgjithshme dhe i zbraz për ripërdorim
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Shpjegimi i ndërfaqes

- `HeavyKeeper::new(k, width, depth)`: krijon një gjurmues me kufirin e lartë Top-K, gjerësinë e kovës dhe numrin e rreshtave të përcaktuara; gjerësia dhe numri i rreshtave kufizohen automatikisht, ndërsa gjerësia rrumbullakoset lart drejt fuqisë së dytë
- `HeavyKeeper::with_k(k)`: krijon një gjurmues me konfigurimin e paracaktuar të qëndrimit L1
- `record(key)`: llogarit hekshejn dhe regjistron një shfaqje të çelësit; kthen frekuencën e vlerësuar aktuale
- `record_with_hash(hash, key)`: regjistron shfaqjen e çelësit duke përdorur hekshejn e parallogaritur; e akseson grumbullin minimal vetëm kur çelësi mund të hyjë në Top-K
- `record_hash(hash)`: përditëson vetëm numërimin e tabelës së kovave, pa prekur grumbullin Top-K
- `estimate(key)`: kthen frekuencën e vlerësuar aktuale të çelësit
- `estimate_hash(hash)`: kthen frekuencën e vlerësuar duke përdorur hekshejn e parallogaritur
- `estimate_batch(hash_li, out)`: kryen vlerësim vektorial në grup të frekuencave të hekshejeve brenda intervalit të paraqetave të përbashkëta
- `decay_all()`: Përdor `fearless_simd` për të zhvendosur numërimet e kubeve dhe numërimet Top-K drejt djathtas për t'i përgjysmuar ato, dhe për të hequr hyrjet që ridheshin në zero.
- `decay_all_scalar()`: Gjysmëjeta totale e implementimit referues skalar, e përdorur për verifikim krahasues.
- `top_li()`: Kthen një feta me çelësa hotspot, të renditur zbritshëm sipas frekuencës së vlerësuar, së bashku me numërimet e tyre.
- `min_top_count()`: Kthen numërimin më të vogël të grumbullit minimal kur ai është i plotë; nëse grumbulli nuk është i plotë ose kufiri është zero, kthen zero.
- `clear()`: E zbraz tabelën e kubeve, Top-K-në dhe gjendjen e burimit të rastësishëm.
- `memory_bytes()`: Kthen kapacitetin e fiks në baitë të tabelës së kubeve dhe vendeve Top-K, pa përfshirë përmbajtjen me gjatësi të ndryshueshme në baitë të çelësave hotspot të rezervuar.
