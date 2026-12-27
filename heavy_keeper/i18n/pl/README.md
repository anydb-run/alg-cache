# heavy_keeper

Śledzenie popularnych kluczy o stałej rezydencji pamięciowej dla środowisk `no_std`, implementujące algorytm wykładniczego zanikania HeavyKeeper.

Przechowuje sygnatury i liczniki w tablicy SoA o stałym rozmiarze; ograniczona sterta minimalna utrzymuje Top-K, a zapis zimnych kluczy wymaga zerowej alokacji w stercie.

Obsługuje przyspieszenie masowego zanikania i masowego szacowania za pomocą [fearless_simd](https://crates.io/crates/fearless_simd); do obliczania haszy używa [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Funkcjonalności

- Stałe zużycie pamięci: tablica kubełków przechowuje `fp_li` i `count_li` oddzielnie; pojemność tablicy oraz liczba slotów Top-K są określone w momencie tworzenia
- Wykładnicze zanikanie: prawdopodobieństwo zanikania obliczane za pomocą tabeli wyszukiwania o stałej precyzji w czasie kompilacji; wbudowane deterministyczne źródło liczb pseudolosowych `xorshift64*`; brak operacji zmiennoprzecinkowych w czasie wykonania
- Zerowa alokacja dla zimnych kluczy: kopie bajtów klucza są alokowane wyłącznie gdy klucz trafia do ograniczonej sterty minimalnej lub ją zastępuje
- Przenośna wektoryzacja: masowe zanikanie o połowę i masowe szacowanie częstotliwości realizowane za pomocą `fearless_simd`; po wyłączeniu `std` automatycznie przełączana jest implementacja skalarna
- Zero niebezpiecznego kodu: czysty bezpieczny Rust; parametry na granicach wyjątków są automatycznie ograniczane; nie wywołuje panicu

## Przykład użycia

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

  // Wyświetl stałą pojemność tablicy, próg sterty oraz szacowaną wartość pojedynczego klucza
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Masowo oszacuj zestaw preobliczonych haszy
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Wyświetl popularne klucze w porządku malejącym według licznika
  println!("top_li        : {:?}", tracker.top_li());

  // Zastosuj globalne zanikanie o połowę i wyczyść strukturę do ponownego wykorzystania
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Opis interfejsu

- `HeavyKeeper::new(k, width, depth)`: tworzy tracker z zadanym limitem Top-K, szerokością kubełków i liczbą wierszy; szerokość i liczba wierszy są automatycznie ograniczane, a szerokość zaokrąglana w górę do potęgi dwójki
- `HeavyKeeper::with_k(k)`: tworzy tracker z domyślną konfiguracją rezydencji L1
- `record(key)`: oblicza hash i rejestruje wystąpienie klucza, zwracając aktualną szacowaną częstotliwość
- `record_with_hash(hash, key)`: rejestruje wystąpienie klucza przy użyciu preobliczonego hasza; dostęp do sterty minimalnej następuje tylko gdy klucz może trafić do Top-K
- `record_hash(hash)`: aktualizuje wyłącznie liczniki w tablicy kubełków, nie modyfikując sterty Top-K
- `estimate(key)`: zwraca aktualną szacowaną częstotliwość klucza
- `estimate_hash(hash)`: zwraca szacowaną częstotliwość na podstawie preobliczonego hasza
- `estimate_batch(hash_li, out)`: wektorowo szacuje częstotliwości haszy w zakresie wspólnego prefiksu
- `decay_all()`: za pomocą `fearless_simd` przesuwa liczniki kubełków i liczniki Top-K o połowę w prawo, usuwając jednocześnie wpisy o zerowym liczniku
- `decay_all_scalar()`: skalarna implementacja referencyjna globalnego zanikania o połowę, służąca do weryfikacji porównawczej
- `top_li()`: zwraca wycinek popularnych kluczy wraz z licznikami, posortowane malejąco według szacowanej częstotliwości
- `min_top_count()`: zwraca najmniejszy licznik w pełnej stercie minimalnej; zwraca zero, gdy sterta nie jest pełna lub limit wynosi zero
- `clear()`: czyści tablicę kubełków, Top-K oraz stan źródła liczb pseudolosowych
- `memory_bytes()`: zwraca stałą pojemność w bajtach tablicy kubełków i slotów Top-K, z wyłączeniem bajtów o zmiennym rozmiarze zarezerwowanych dla popularnych kluczy
