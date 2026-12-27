# heavy_keeper

Ein für `no_std`-Umgebungen konzipierter Hot-Key-Tracker mit permanenter Speicherzuweisung, der den exponentiellen Verfallsalgorithmus von HeavyKeeper implementiert.

Fingerabdrücke und Zählwerte werden in einer SoA-Tabelle fester Größe gespeichert; ein beschränkter Min-Heap verwaltet Top-K, während das Schreiben kalter Keys ohne Heap-Allokation auskommt.

Unterstützt die Beschleunigung von Batch-Verfall und Batch-Schätzung über [fearless_simd](https://crates.io/crates/fearless_simd); für die Hash-Berechnung wird [ihash](https://crates.io/crates/ihash) verwendet.

${ ./bench.md }

## Features

- Fester Speicherbedarf: Die Bucket-Tabelle speichert `fp_li` und `count_li` getrennt; die Tabellengröße sowie die Top-K-Slots werden bei der Erstellung festgelegt
- Exponentieller Verfall: Die Verfallswahrscheinlichkeit wird zur Kompilierzeit über eine Festpunkt-Nachschlagetabelle berechnet; eine deterministische `xorshift64*`-Pseudozufallsquelle ist integriert, sodass zur Laufzeit keine Gleitkommaberechnungen anfallen
- Keine Allokation für kalte Keys: Kopien der Key-Bytes werden nur dann allokiert, wenn ein Key in den beschränkten Min-Heap aufgenommen oder dort ersetzt wird
- Portables Vektorisierung: Batch-Halbwertszeit-Verfall und Batch-Frequenzschätzung werden über `fearless_simd` ausgeführt; bei deaktiviertem `std` erfolgt automatisch ein Rückgriff auf die skalare Implementierung
- Kein unsicherer Code: Rein in sicherem Rust geschrieben; Grenzwertparameter werden automatisch begrenzt, ohne einen Panic auszulösen

## Anwendungsbeispiel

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

  // Ausgabe der festen Tabellengröße, der Heap-Schwelle und des Schätzwerts für einen einzelnen Key
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Batch-Schätzung einer Gruppe vorgerechneter Hashes
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Ausgabe der Hot Keys absteigend nach Zählwert
  println!("top_li        : {:?}", tracker.top_li());

  // Globaler Halbwertszeit-Verfall und anschließende Leerrückgabe zur Wiederverwendung
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Schnittstellenbeschreibung

- `HeavyKeeper::new(k, width, depth)`: Erstellt einen Tracker mit der angegebenen Top-K-Obergrenze, Bucket-Breite und Zeilenanzahl; Breite und Zeilenanzahl werden automatisch begrenzt, wobei die Breite nach oben auf eine Zweierpotenz gerundet wird
- `HeavyKeeper::with_k(k)`: Erstellt einen Tracker mit der standardmäßigen L1-Residenzkonfiguration
- `record(key)`: Berechnet den Hash und zeichnet ein Vorkommen des Keys auf; gibt die aktuelle geschätzte Frequenz zurück
- `record_with_hash(hash, key)`: Zeichnet ein Key-Vorkommen mit einem vorgerechneten Hash auf; der Min-Heap wird nur dann aufgerufen, wenn der Key potenziell in Top-K aufgenommen wird
- `record_hash(hash)`: Aktualisiert ausschließlich die Zählwerte der Bucket-Tabelle, ohne den Top-K-Heap zu beeinflussen
- `estimate(key)`: Gibt die aktuelle geschätzte Frequenz des Keys zurück
- `estimate_hash(hash)`: Gibt die geschätzte Frequenz anhand des vorgerechneten Hashs zurück
- `estimate_batch(hash_li, out)`: Führt eine vektorisierte Batch-Schätzung der Hash-Frequenzen im Bereich gemeinsamer Präfixe durch
- `decay_all()`: Verschiebt mithilfe von `fearless_simd` die Zählwerte der Buckets und des Top-K-Heaps global um eine Stelle nach rechts (Halbierung) und entfernt Einträge mit null Zählwert
- `decay_all_scalar()`: Globale Halbwertszeit-Verfallsoperation der skalaren Referenzimplementierung, zur Vergleichsvalidierung
- `top_li()`: Gibt einen Slice der Hot Keys absteigend nach geschätzter Frequenz sowie deren Zählwerte zurück
- `min_top_count()`: Gibt den kleinsten Zählwert des vollen Min-Heaps zurück; bei unvollem Heap oder einer Obergrenze von null wird null zurückgegeben
- `clear()`: Leert die Bucket-Tabelle, den Top-K-Heap sowie den Zustand der Zufallsquelle
- `memory_bytes()`: Gibt die feste Byte-Kapazität der Bucket-Tabelle und der Top-K-Slots zurück, ohne die Byte-Inhalte variabler Länge der reservierten Hotkeys
