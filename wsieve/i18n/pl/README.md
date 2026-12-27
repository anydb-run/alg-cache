# wsieve

Kompaktowa biblioteka pamięci podręcznej z podwójnymi limitami (liczba wpisów i całkowita waga) oparta na algorytmie ewikcji SIEVE (NSDI 2024), obsługująca `no_std` oraz `alloc`.

Wewnętrznie wykorzystuje pojedynczą tablicę slotów do przechowywania kluczy, wartości, wag, znaczników dostępu oraz połączeń w kolejce, współpracując z `HashTable<u32>` z [hashbrown](https://crates.io/crates/hashbrown) oraz `IHasher` z [ihash](https://crates.io/crates/ihash) do indeksowania slotów. Każdy klucz jest przechowywany tylko raz; przy trafieniu w odczycie ustawiany jest jedynie znacznik `visited`, bez przemieszczania węzłów listy. Wskaźnik ewikcji `hand` skanuje od najstarszego do najnowszego elementu, dając drugą szansę odwiedzanym wpisom.

## Ocena wydajności

Środowisko testowe to Apple M2 Max, z profilu `bench` (optymalizacja przy pełnym linkowaniu). Porównanie z dwukierunkową listą LRU opartą na tej samej tabeli mieszającej, przy rozkładzie Zipfa (przestrzeń kluczy 8× pojemności, 200 000 operacji).

- Pojemność 4096, limit wagi 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), wskaźnik niepowodzeń 23,39%
  - LRU: 11,84 ns/op (84,44 Mops/s), wskaźnik niepowodzeń 26,88%
  - Stosunek czasu wykonania: 1,00, spadek wskaźnika niepowodzeń o 3,49 p.p.
- Pojemność 16384, limit wagi 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), wskaźnik niepowodzeń 24,42%
  - LRU: 12,36 ns/op (80,90 Mops/s), wskaźnik niepowodzeń 25,40%
  - Przyspieszenie: 1,06, spadek wskaźnika niepowodzeń o 0,98 p.p.

## Funkcjonalności

- Ściśle utrzymuje podwójne niezmienniki: `len() <= max_entry()` oraz `weight() <= max_weight()`
- Konstrukcja odrzuca zerowe limity oraz limity wpisów przekraczające `u32::MAX`; zapisy lub aktualizacje z wagą przekraczającą `max_weight` są odrzucane, a w przypadku niepowodzenia nie modyfikują istniejącego stanu pamięci podręcznej
- Ścieżka trafienia nie wymaga reorganizacji listy ani dodatkowych alokacji na stercie; obsługuje zapytania z zapożyczonymi kluczami
- Dostarcza interfejs callbacku do zapisu `insert_on_evict`, pozwalając uniknąć alokacji `Vec` w ścieżce o wysokiej częstotliwości ewikcji
- Obsługuje wpisy o zerowej wadze, które nadal podlegają ograniczeniu liczby wpisów
- Wykorzystuje listę wolnych slotów do ponownego użycia pamięci; `shrink_to_fit` pozwala odzyskać puste sloty na końcu i skompresować indeks
- Czysta implementacja w Rust, bez użycia `unsafe`

## Przykład użycia

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Oznacz page:1 jako odwiedzone, aby podczas skanowania ewikcji zachować dla niego drugą szansę.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Po wstawieniu page:4 całkowita waga przekracza limit (1200 > 1024), co powoduje ewikcję nieodwiedzonego page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Zapisy przekraczające limit wagi są odrzucane i nie modyfikują istniejących wpisów.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Opis interfejsu

- `WSieve`: główny obiekt pamięci podręcznej
  - Konstrukcja i stan: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Zapytania: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Zapisy i usuwanie: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: wynik zwracany przez `insert`, zawierający `replaced` oraz `evicted_li`
- `Iter`: iterator przechodzący po wpisach pozostających w pamięci podręcznej w kolejności od najnowszego do najstarszego, bez modyfikowania znaczników dostępu
- `Error`: wyliczenie błędów (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementujące `Display` oraz `core::error::Error`
