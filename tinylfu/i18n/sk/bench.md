## Testovanie výkonu

Testovacie prostredie: Apple M2 Max. Skutočné merania sa vykonali s konfiguračným súborom `bench` (optimalizácia pri zapnutom úplnom prepojení). Všetky cesty prešli overením deterministických výsledkov so zhodnými otlačkami.

- `record_hash`: 8,24 ns/op, priepustnosť 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, priepustnosť 210,72 M op/s
- `admit_hash`: 8,46 ns/op, priepustnosť 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, priepustnosť 324,28 M op/s
- `reset` – vektorová cesta: 3310,53 ns/op
- `reset` – skalárna cesta: 3366,95 ns/op (zlepšenie cca 1,02×, obmedzené najmä šírkou pásma zápisu do pamäte)
- Konštantná spotreba pamäte: 196608 B
