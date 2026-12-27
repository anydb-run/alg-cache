## Leistungsbewertung

Die Testumgebung basiert auf Apple M2 Max. Die Messungen wurden mit der `bench`-Konfigurationsdatei (Optimierung bei aktivierter vollständiger Verknüpfung) durchgeführt. Alle Pfade wurden mittels deterministischer Ergebnisprüfungen auf Fingerabdruck-Konsistenz verifiziert.

- `record_hash`: 8,24 ns/op, p99 9,58 ns, Durchsatz 121,35 M op/s
- `estimate_hash`: 4,70 ns/op, p99 4,77 ns, Durchsatz 212,62 M op/s
- `estimate_batch`: 2,47 ns/op, p99 2,60 ns, Durchsatz 404,99 M op/s
- `decay_all`-Vektorpfad: 0,05 ns/Slot, Durchsatz 19786,60 M op/s
- `decay_all`-Skalarpfad: 0,05 ns/Slot, Durchsatz 20125,91 M op/s (vom Compiler automatisch vektorisiert; beide sind durch die Bandbreite des L1-Caches begrenzt)
- Konstanter Speicherbedarf: 34816 B
