# heavy_keeper

Tracker de chei fierbinți în memorie rezidentă pentru medii `no_std`, implementând algoritmul de atenuare exponențială HeavyKeeper.

Stochează amprentele și numărătoarele într-o tabelă de gălăști SoA de dimensiune fixă, completată cu o stivă minimă delimitată pentru întreținerea Top-K; scrierile de chei reci implică zero alocări pe stivă.

Permite accelerarea atenuării în lot și a estimării în lot prin [fearless_simd](https://crates.io/crates/fearless_simd), iar calculul hash-urilor folosește [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Funcționalități

- Imprizant de memorie fix: tabla de gălăști stochează `fp_li` și `count_li` separat, iar capacitatea tabelului și sloturile Top-K sunt determinate la creare.
- Atenuare exponențială: probabilitatea de atenuare se calculează la compilare prin tabelă de punct fix, cu sursă pseudo-aleatorie deterministă `xorshift64*` integrată; fără operații cu virgulă mobilă la runtime.
- Zero alocări pentru chei reci: o copie a octeților cheii se aloacă doar când o cheie intră sau înlocuiește în stiva minimă delimitată.
- Vectorizare portabilă: atenuare prin înjumătățire în lot și estimare a frecvenței în lot prin `fearless_simd`, cu revenire automată la implementarea scalară când `std` este dezactivat.
- Zero cod nesigur: scris integral în Rust sigur, parametrii la graniță se înlătură automat, nu se declanșează panic.

## Demonstrare de utilizare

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

  // Afișează capacitatea fixă a tabelului, pragul stivei și valoarea estimată pentru o singură cheie
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Estimează în lot un set de hash-uri precompute
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Afișează cheile fierbinți în ordine descrescătoare după valoarea numărătorii
  println!("top_li        : {:?}", tracker.top_li());

  // Injumătățește global și golește pentru reutilizare
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Descrierea interfeței

- `HeavyKeeper::new(k, width, depth)`: creează un tracker cu limita Top-K, lățimea gălăștilor și numărul de rânduri specificate; lățimea și numărul de rânduri se înlătură automat, lățimea fiind rotunjită la puterea lui doi superioară.
- `HeavyKeeper::with_k(k)`: creează un tracker cu configurația L1 rezidentă implicită
- `record(key)`: calculează hash-ul și înregistrează o apariție a cheii, returnând frecvența estimată curentă
- `record_with_hash(hash, key)`: înregistrează apariția cheii cu hash precomputat, accesează stiva minimă doar când cheia poate intra în Top-K
- `record_hash(hash)`: actualizează doar numărătoarele din tabla de gălăști, fără a atinge stiva Top-K
- `estimate(key)`: returnează frecvența estimată curentă a cheii
- `estimate_hash(hash)`: returnează frecvența estimată în baza hash-ului precomputat
- `estimate_batch(hash_li, out)`: estimează vectorizat și în lot frecvențele hash-urilor din intervalul prefixului comun
- `decay_all()`: folosește `fearless_simd` pentru a înjumătăți prin deplasare la dreapta numărătoarele din gălăști și ale Top-K, eliminând intrările ajunse la zero
- `decay_all_scalar()`: înjumătățire globală prin implementarea scalară de referință, utilizată pentru verificare comparativă
- `top_li()`: returnează o felie de chei fierbinți ordonată descrescător după frecvența estimată, împreună cu numărătoarele
- `min_top_count()`: returnează numărătoarea minimă din stiva minimă completă; returnează zero dacă stiva nu este plină sau dacă limita este zero
- `clear()`: golește tabla de gălăști, Top-K și starea sursei aleatoare
- `memory_bytes()`: returnează capacitatea fixă în octeți a tablei de gălăști și a sloturilor Top-K, fără a include conținutul de lungime variabilă al octeților cheilor fierbinți reținute
