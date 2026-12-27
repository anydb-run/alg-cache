## Vyhodnocení výkonu

Testovací prostředí: Apple M2 Max, naměřeno pomocí profilu `bench` (plná optimalizace při spajování), všechny cesty prošly ověřením deterministických kontrolních otisků.

- `record_hash`: 8,24 ns/op, propustnost 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, propustnost 210,72 M op/s
- `admit_hash`: 8,46 ns/op, propustnost 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, propustnost 324,28 M op/s
- `reset` vektorová cesta: 3310,53 ns/op
- `reset` skalární cesta: 3366,95 ns/op (zrychlení přibližně 1,02×, omezeno především šířkou pásma zápisu do paměti)
- Konstantní obsazování paměti: 196608 B
