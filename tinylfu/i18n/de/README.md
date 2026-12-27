# tinylfu

Ein TinyLFU-Frequenzadmissionsfilter mit konstantem Speicherverbrauch, basierend auf einem Count-Min-Sketch, einem Watchman-Bloom-Filter und periodischer halber Abklingung, der Single-Scan-Verkehr bei minimalem Speicheraufwand abfängt und die Cache-Trefferquote erhöht.

Unterstützt die Ausführung in `no_std`-Umgebungen; die halbe Abklingung und das Zurücksetzen werden durch Vektoranweisungen von [fearless_simd](https://crates.io/crates/fearless_simd) beschleunigt, das Hashing roher Schlüssel wird von [ihash](https://crates.io/crates/ihash) bereitgestellt – die gesamte Implementierung ist frei von unsicherem Code.

${ ./bench.md }

## Gebrauchsdemo

```rust
use tinylfu::TinyLfu;

fn main() {
  // Filter mit etwa 1024 aktiven Einträgen initialisieren.
  let mut filter = TinyLfu::new(1024);

  // Heiße Schlüssel mehrfach, kalte Schlüssel einmalig erfassen.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Frequenzschätzung eines einzelnen Eintrags abfragen.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Zulassung nur, wenn die Kandidatenfrequenz strikt höher als die des verdrängten Eintrags ist.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Stufenerfassung und -abfrage vorab gehashter Schlüssel.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Sketch per Vektoranweisung halbieren und Watchman-Filter leeren.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## API-Referenz

- `TinyLfu::new`: Leitet die Sketch-Breite, Watchman-Bitbreite und den Halbierungsschwellenwert automatisch aus der erwarteten Größe heißer Schlüssel ab.
- `TinyLfu::with_params`: Spezifiziert explizit die Sketch-Breite, Watchman-Bitbreite und den Abkling-Schwellenwert; runden automatisch auf die nächste Zweierpotenz auf und behandeln Nullwerte bzw. sehr kleine Parameter sicher; ist die Watchman-Bitbreite null, wird die Watchman-Filterung übersprungen; ist der Schwellenwert null, wird die automatische Halbierung deaktiviert.
- `record_hash`, `record_key`: Erfassen einen einzelnen Zugriff und geben die aktuelle, gesättigte Frequenzschätzung zurück.
- `record_batch`: Stufenerfassung vorab gehashter Schlüssel; innerhalb von Intervallen, die kein Abklingfenster auslösen, wird der verschränkte Schnellpfad verwendet.
- `estimate_hash`, `estimate_key`: Abfrage der aktuellen Frequenzschätzung für einen einzelnen Eintrag.
- `estimate_batch`: Verschränkte Batch-Abfrage der Frequenzschätzung für den überlappenden Präfix zweier Slices.
- `admit_hash`, `admit_key`: Liefert wahr, wenn die Kandidatenfrequenz strikt höher als die des zu verdrängenden Eintrags ist.
- `reset`: Halbierung aller Sketch-Zähler per Vektoranweisung, Nullsetzen des Watchman-Filters und Halbierung der Stichprobenzähler.
- `clear`: Nullsetzen von Sketch, Watchman-Filter und Stichprobenzähler.
- `memory_bytes`: Gibt die Anzahl der im Heap belegten Byte für Sketch- und Watchman-Puffer zurück.

## Designaspekte

- Die Frequenzzählung verwendet vierbitige Sättigungszähler mit fester Obergrenze von fünfzehn, um eine langfristige Monopolisierung durch Hotspots zu verhindern und den Speicherverbrauch minimal zu halten.
- In jedem Achte-Byte-Block sind vier Zählerzeilen gepackt; Einzelabfrage und -aktualisierung liegen innerhalb desselben Cache-Blocks, während extern ein durchgehendes Byte-Array bereitsteht, um die Vektorhalbierung zu unterstützen.
- Der Watchman-Filter fängt zum ersten Mal auftretende Schlüssel ab, damit Einmal-Scan-Daten den Haupt-Sketch nicht verunreinigen; bei der Halbierung wird er synchron nullgesetzt.
- Die `std`-Feature ist standardmäßig aktiviert, um den Vektorbefehlssatz dynamisch zu erkennen; bei Deaktivierung der Standard-Features wird auf einen rein sicheren skalaren Pfad zurückgefallen, der vollständig `no_std`-kompatibel ist.
