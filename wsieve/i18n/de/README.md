# wsieve

Kompakte Caching-Bibliothek mit doppelten Begrenzungen (Eintragszahl und Gesamtgewicht) auf Basis des SIEVE-Eviktionsalgorithmus (NSDI 2024), unterstützt `no_std` und `alloc`.

Intern wird ein einzelnes Slot-Array zur Speicherung von Schlüsseln, Werten, Gewichten, Zugriffsmerkmalen und Queue-Verknüpfungen verwendet, ergänzt durch die `HashTable<u32>` von [hashbrown](https://crates.io/crates/hashbrown) und die `IHasher`-Index-Slots von [ihash](https://crates.io/crates/ihash). Jeder Schlüssel wird nur einmal gespeichert; bei einem Treffer wird lediglich das `visited`-Flag gesetzt, ohne dass Knoten in der verketteten Liste verschoben werden. Der Eviktionszeiger `hand` scannt vom ältesten zum neuesten Ende und gewährt bereits aufgerufenen Einträgen eine zweite Chance.

## Leistungsbewertung

Die Testumgebung ist ein Apple M2 Max mit dem `bench`-Profil (Optimierung bei aktivierter vollständiger Verknüpfung). Im Vergleich zur bidirektionalen verketteten LRU auf derselben Hash-Tabelle wird eine Zipf-Verteilung verwendet (Schlüsselraum achtmal so groß wie die Kapazität, 200.000 Operationen).

- Kapazität 4096, Gewichtsobergrenze 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), Fehlerrate 23,39 %
  - LRU: 11,84 ns/op (84,44 Mops/s), Fehlerrate 26,88 %
  - Zeitverhältnis: 1,00-fach, Fehlerrate um 3,49 Prozentpunkte gesenkt
- Kapazität 16384, Gewichtsobergrenze 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), Fehlerrate 24,42 %
  - LRU: 12,36 ns/op (80,90 Mops/s), Fehlerrate 25,40 %
  - Beschleunigung: 1,06-fach, Fehlerrate um 0,98 Prozentpunkte gesenkt

## Funktionen

- Strenge Aufrechterhaltung der beiden Invarianten `len() <= max_entry()` und `weight() <= max_weight()`
- Konstruktion lehnt eine Null-Begrenzung sowie eine Eintragsobergrenze ab, die `u32::MAX` überschreitet; Schreib- oder Aktualisierungsversuche mit einem Gewicht jenseits von `max_weight` werden abgelehnt, ohne den bestehenden Cache-Zustand zu verändern
- Trefferpfad ohne Neuordnung der verketteten Liste und ohne zusätzliche Heap-Allokationen; unterstützt Abfragen mit ausgeliehenen Schlüsseln
- Stellt eine Callback-Schreibschnittstelle `insert_on_evict` bereit, die bei häufigen Eviktionspfaden die Allokation von `Vec` vermeidet
- Unterstützt Einträge mit Nullgewicht, die weiterhin der Eintragsobergrenze unterliegen
- Wiederverwendung von Speicher über eine Liste freier Slots; `shrink_to_fit` kann leere End-Slots zurückgewinnen und den Index komprimieren
- Reine, sichere Rust-Implementierung ohne `unsafe`

## Anwendungsbeispiel

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Markiert page:1 als aufgerufen, sodass es beim Eviktions-Scan eine zweite Chance erhält.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Nach dem Einfügen von page:4 überschreitet das Gesamtgewicht die Obergrenze (1200 > 1024), woraufhin das nicht aufgerufene page:2 evikiert wird.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Schreibversuche, die die Gewichtsobergrenze überschreiten, werden abgelehnt, ohne die bestehenden Einträge zu verändern.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Schnittstellenbeschreibung

- `WSieve`: Haupt-Cache
  - Konstruktion und Zustand: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Abfragen: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Schreiben und Löschen: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: Rückgabewert von `insert`, enthält `replaced` und `evicted_li`
- `Iter`: Iterator, der die verbliebenen Einträge in absteigender Reihenfolge (vom neuesten zum ältesten) durchläuft, ohne die Zugriffsmerkmale zu verändern
- `Error`: Fehleraufzählung (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementiert `Display` und `core::error::Error`
