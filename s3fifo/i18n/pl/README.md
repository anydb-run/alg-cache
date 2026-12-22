# s3fifo

Jednowątkowy bufor pamięci S3-FIFO odporny na kontaminację skanowania, z rozliczaniem według wagi bajtów.

Opiera się na strukturze trzech kolejek S3-FIFO (kolejka small pochłania jednorazowe sekwencyjne skanowania, kolejka main utrzymuje często odwoływane elementy, kolejka ghost zapisuje podsumowania elementów usuniętych z small, co umożliwia bezpośrednie przeniesienie przy ponownym dostępie). Podczas zapisu i usuwania ściśle kontroluje, aby całkowite zużycie bajtów nie przekraczało limitu. Wewnętrznie wykorzystuje pojedynczy indeks haszujący, inwazyjną dwukierunkową kolejkę oraz ponowne wykorzystanie slotów, co eliminuje kopiowanie kluczy i powtarzane obliczanie haseł na ścieżkach o wysokiej częstotliwości dostępu.

## Przykład użycia

```rust
use s3fifo::S3Fifo;

fn main() {
  // Utwórz bufor z limitem 1000 bajtów (kolejka small zajmuje ok. 100 bajtów, kolejka main ok. 900 bajtów).
  let mut cache = S3Fifo::new(1000);

  // Zapisz często odwoływane elementy i zwiększ częstotliwość dostępu za pomocą get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek jedynie odczytuje wartość, nie zwiększając częstotliwości dostępu.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Jednorazowe sekwencyjne skanowanie wypełnia kolejkę small, nie usuwając często odwoływanych elementów z kolejki main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Zmniejsz budżet w trakcie działania; nadwyżka zostanie natychmiast usunięta zgodnie z polityką.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Usuń elementy ręcznie i wyczyść bufor.
  let removed = cache.remove(&3);
  println!("removed key 3: {removed:?}");
  cache.clear();
  println!(
    "after clear -> empty: {}, used_byte: {}",
    cache.is_empty(),
    cache.used_byte()
  );
}
```

## Opis interfejsu

- `S3Fifo::new`: Tworzy instancję bufora z podanym maksymalnym budżetem bajtowym (minimum 1 bajt).
- `max_byte` i `used_byte`: Pobierają odpowiednio aktualny limit budżetu oraz liczbę zajętych bajtów.
- `len` i `is_empty`: Pobierają odpowiednio liczbę aktualnie istniejących elementów oraz informację o tym, czy bufor jest pusty.
- `set_max_byte`: Dynamicznie dostosowuje budżet bajtowy i natychmiast usuwa elementy przekraczające nowy limit.
- `get` i `peek`: Odczytują wartość z bufora; `get` zwiększa licznik częstotliwości, a `peek` nie zmienia stanu ewikcji.
- `insert`: Zapisuje lub nadpisuje element z podanym `weight_byte`; gdy pojedynczy element przekracza limit, usuwa stary klucz i zwraca `false`.
- `remove` i `clear`: Usuwa określony klucz i zwalnia liczbę bajtów, albo czyści wszystkie elementy oraz rekordy ghost.

## Zależności

- [ihash](https://crates.io/crates/ihash)
