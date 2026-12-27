## Leistungsbenchmark

Testumgebung: Apple M2 Max, gemessen mit dem `bench`-Konfigurationsprofil (Whole-Link-Time-Optimierung aktiviert). Alle Pfade bestanden die deterministische Ergebnisvalidierung – die Prüfsummen sind konsistent.

- `record_hash`: 8,24 ns/op, Durchsatz 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, Durchsatz 210,72 M op/s
- `admit_hash`: 8,46 ns/op, Durchsatz 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, Durchsatz 324,28 M op/s
- `reset` Vektorpfad: 3310,53 ns/op
- `reset` Skalarpfad: 3366,95 ns/op (Verbesserung ca. 1,02×, hauptsächlich durch die Schreibbandbreite des Speichers begrenzt)
- Konstanter Speicherbedarf: 196608 B
