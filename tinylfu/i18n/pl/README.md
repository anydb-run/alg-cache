# tinylfu

Filtr dopuszczenia częstotliwości TinyLFU o stałym zapotrzebowaniu na pamięć, oparty na szkicu licznika minimalnego, filtrze Blooma strażniczym oraz okresowym wygaszaniu przez połowienie; przy niezwykle niskim koszcie pamięci blokuje ruch z pojedynczego skanu i podnosi trafność bufora.

Obsługiwane jest działanie w środowisku bez biblioteki standardowej; wygaszanie przez połowienie i zerowanie przyspieszają instrukcje wektorowe [fearless_simd](https://crates.io/crates/fearless_simd), a haszowanie surowych kluczy zapewnia [ihash](https://crates.io/crates/ihash). Całość pozbawiona jest kodu niebezpiecznego.

${ ./bench.md }

## Przykład użycia

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inicjalizacja filtra dla ok. 1024 aktywnych elementów.
  let mut filter = TinyLfu::new(1024);

  // Zarejestruj kilka razy klucze gorące, raz klucze zimne.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Pobierz szacunkową częstotliwość pojedynczego elementu.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Dopuszczono tylko, gdy częstotliwość kandydata jest ściśle wyższa niż częstotliwość elementu usuniętego.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Masowa rejestracja i masowe zapytania o wstępnie zhaszowane klucze.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Połowie szkicu instrukcjami wektorowymi i wyczyszczenie filtra strażniczego.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Opis interfejsu

- `TinyLfu::new`: automatyczne wyznaczanie szerokości szkicu, szerokości bitowej filtra strażniczego oraz progu połowienia na podstawie oczekiwanej skali gorących kluczy.
- `TinyLfu::with_params`: jawne określenie szerokości szkicu, szerokości bitowej filtra strażniczego i progu wygaszania; wartości są automatycznie zaokrąglane do górnej potęgi dwójki, z bezpieczną obsługą zer i bardzo małych parametrów; przy zerowej szerokości bitowej filtra strażniczego pomijane jest filtrowanie strażnicze, a przy zerowym progu wyłączane jest automatyczne połowienie.
- `record_hash`, `record_key`: rejestracja pojedynczego dostępu z zwróceniem bieżącego szacunku częstotliwości po nasyceniu.
- `record_batch`: masowa rejestracja wstępnie zhaszowanych kluczy; w przedziałach nie uruchamiających okna wygaszania stosowana jest szybka ścieżka przeplatana.
- `estimate_hash`, `estimate_key`: pobranie bieżącego szacunku częstotliwości pojedynczego elementu.
- `estimate_batch`: masowe zapytanie o szacunki częstotliwości wspólnego przedniego fragmentu dwóch wycinków, prowadzone w sposób przeplatany.
- `admit_hash`, `admit_key`: zwrócenie wartości true, gdy częstotliwość kandydata jest ściśle wyższa niż częstotliwość elementu eliminowanego.
- `reset`: jednorodne połowienie liczników szkicu instrukcjami wektorowymi, zerowanie filtra strażniczego oraz połowienie licznika próbek.
- `clear`: zerowanie szkicu, filtra strażniczego oraz licznika próbek.
- `memory_bytes`: zwrócenie liczby bajtów pamięci sterty zajętych przez bufor szkicu i bufor filtra strażniczego.

## Kluczowe elementy projektowe

- Liczona częstotliwość wykorzystuje 4-bitowe liczniki nasycające o stałym górnym limicie piętnastu, zapobiegając długotrwałemu dominowaniu gorących kluczy i utrzymując minimalne zajęcie pamięci.
- W każdym ośmiobajtowym bloku zapakowano cztery wiersze liczników; pojedyncze zapytanie i aktualizacja mieszczą się w tej samej linii bufora, a na zewnątrz prezentowana jest ciągła tablica bajtów w celu wspomagania wektorowego połowienia.
- Filtr strażniczy blokuje klucze pojawiające się po raz pierwszy, zapobiegając zanieczyszczeniu głównego szkicu danymi z jednorazowego skanu; przy połowieniu jest synchronicznie zerowany.
- Domyślnie włączona cecha `std` umożliwia dynamiczne wykrywanie zestawu instrukcji wektorowych; po wyłączeniu cech domyślnych system przechodzi na czysto bezpieczną ścieżkę skalarową, zapewniając pełną kompatybilność ze środowiskiem bez biblioteki standardowej.
