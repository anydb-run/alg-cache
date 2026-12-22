# s3fifo

Ein S3-FIFO-Ein-Thread-Speicher-Cache mit bytegewichtsbasierter Abrechnung und Schutz vor Scanning-Verschmutzung.

Basierend auf der S3-FIFO-Drei-Queue-Struktur (die small-Queue fängt einmalige sequentielle Scans ab, die main-Queue behält hochfrequente Hotspot-Einträge bei, die ghost-Queue speichert Zusammenfassungen aus der small-Queue, um bei erneuten Zugriffen eine direkte Beförderung zu ermöglichen) wird beim Schreiben und Auslagern die Gesamtbelegung in Bytes strikt unter dem Limit gehalten. Intern kommen ein einzelner Hash-Index, eine invasive doppelt verkettete Queue und Slot-Wiederverwendung zum Einsatz, um Schlüssel-Klonen und wiederholte Hash-Berechnungen auf den Hotspot-Pfaden zu vermeiden.

## Anwendungsbeispiel

```rust
use s3fifo::S3Fifo;

fn main() {
  // Erstellen eines Caches mit einem Limit von 1000 Bytes (small-Queue ca. 100 Bytes, main-Queue ca. 900 Bytes).
  let mut cache = S3Fifo::new(1000);

  // Hotspot-Einträge schreiben und die Zugriffshäufigkeit durch get erhöhen.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek liest lediglich den Wert, ohne die Zugriffshäufigkeit zu erhöhen.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Ein einzelner sequentieller Scan füllt die small-Queue, ohne Hotspot-Einträge aus der main-Queue auszulagern.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Laufzeit-Budget reduzieren; die überschüssigen Einträge werden sofort gemäß der Strategie ausgelagert.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Einträge manuell löschen und den Cache leeren.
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

## Schnittstellenbeschreibung

- `S3Fifo::new`: Erzeugt eine Cache-Instanz mit einem festgelegten maximalen Byte-Budget (Untergrenze: 1 Byte).
- `max_byte` und `used_byte`: Ermitteln das aktuelle Budgetlimit bzw. die bereits belegte Byteanzahl.
- `len` und `is_empty`: Ermitteln die aktuelle Anzahl lebender Einträge bzw. den Leerzustand.
- `set_max_byte`: Passt das Byte-Budget dynamisch an und lagert überschüssige Einträge sofort aus.
- `get` und `peek`: Lesen den Cachewert; `get` erhöht den Häufigkeitszähler, `peek` verändert den Auslagerungszustand nicht.
- `insert`: Schreibt oder überschreibt einen Eintrag gemäß dem explizit angegebenen `weight_byte`; überschreitet ein einzelner Eintrag das Limit, wird der alte Schlüssel gelöscht und `false` zurückgegeben.
- `remove` und `clear`: Entfernen einen bestimmten Schlüssel und geben die zugehörige Byteanzahl frei bzw. leeren alle Einträge und ghost-Aufzeichnungen.

## Abhängigkeiten

- [ihash](https://crates.io/crates/ihash)
