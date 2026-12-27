# heavy_keeper

Trajler vročih ključev v trajnem pomnilniku za okolja `no_std`, ki implementira algoritem eksponentnega upadanja HeavyKeeper.

Za shranjevanje prstnih odtisov in števcov uporablja tabelo SoA s fiksnimi vedri, z omejenim minimalnim kupom vzdržuje Top-K; ob zapisu hladnih ključev ni dodeljevanja v kup.

Podpira pospeševanje množičnega upadanja in množičnega ocenjevanja prek [fearless_simd](https://crates.io/crates/fearless_simd); izračun hashev uporablja [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Značilnosti

- Fiksen pomnilniški vložek: tabela vedrov ločeno shranjuje `fp_li` in `count_li`; prostornina tabele in mesta Top-K sta določena ob ustvarjanju
- Eksponentno upadanje: verjetnost upadanja se izračuna s tabelo fiksnega komaja v času prevajanja; vgrajen deterministični generator psevdonaključnih števil `xorshift64*`; med izvajanjem ni izračunov s plavajočo vejico
- Brez dodeljevanja za hladne ključe: kopija bajtov ključa se dodeli le, ko ključ vstopi v omejeni minimalni kup ali ga nadomesti
- Prenosljiva vektorizacija: z `fearless_simd` izvaja množično upadanje na polovično vrednost in množično ocenjevanje frekvenc; ob izklopljenem `std` se samodejno preklopi na skalarne implementacije
- Brez nevarne kode: napisano v povsem varnem Rustu; mejni parametri se samodejno omejijo, ne sproži se panika

## Primer uporabe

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

  // Prikaži fiksno prostornino tabele, prag kupa in ocenjeno vrednost posameznega ključa
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Množično oceni skupino vnaprej izračunanih hashev
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Prikaži vroče ključe po padajoči vrednosti števca
  println!("top_li        : {:?}", tracker.top_li());

  // Izvedi celotno upadanje na polovično vrednost, počisti in ponovno uporabi strukturo
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Opis vmesnika

- `HeavyKeeper::new(k, width, depth)`: ustvari trajler z določeno zgornjo mejo Top-K, širino vedrov in številom vrstic; širina in število vrstic se samodejno omejita, širina pa se zaokroži navzgor na potenco števila dva
- `HeavyKeeper::with_k(k)`: ustvari trajler s privzeto konfiguracijo stalne prisotnosti v L1
- `record(key)`: izračuna hash in zabeleži en pojav ključa, vrne pa trenutno ocenjeno frekvenco
- `record_with_hash(hash, key)`: z vnaprej izračunanim hashem zabeleži pojav ključa; do minimalnega kupa dostopa le, ko ključ lahko vstopi v Top-K
- `record_hash(hash)`: posodobi le števce v tabeli vedrov, ne posega v kup Top-K
- `estimate(key)`: vrne trenutno ocenjeno frekvenco ključa
- `estimate_hash(hash)`: na podlagi vnaprej izračunanega hasha vrne ocenjeno frekvenco
- `estimate_batch(hash_li, out)`: vektorizirano množično oceni frekvence hashev znotraj območja skupnih predpon
- `decay_all()`: z `fearless_simd` premakne števce vedrov in števce Top-K za eno mesto v desno (prepolovitev) ter odstrani elemente, ki so padli na nič
- `decay_all_scalar()`: celotno upadanje na polovično vrednost v skalarnej referenčni implementaciji, namenjeno primerjalni preverjanju
- `top_li()`: vrne rezino vročih ključev in njihovih števcov, razvrščenih po padajoči ocenjeni frekvenci
- `min_top_count()`: vrne najmanjši števec polnega minimalnega kupa; če kup ni poln ali je zgornja meja nič, vrne 0
- `clear()`: počisti tabelo vedrov, Top-K in stanje generatorja naključnih števil
- `memory_bytes()`: vrne fiksno bajtovno prostornino tabele vedrov in mest Top-K, ne vključuje pa spremenljivo dolgih bajtov, rezerviranih za vroče ključe
