## Testovanie výkonu

Testovacie prostredie je Apple M2 Max; merania sa vykonali s konfiguračným súborom `bench` (optimalizácia pri zapnutom úplnom prepojení). Všetky cesty prešli overením deterministických výsledkov – otlačky sa zhodujú.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, priepustnosť 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, priepustnosť 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, priepustnosť 404.99 M op/s
- Vektorová cesta `decay_all`: 0.05 ns/slot, priepustnosť 19786.60 M op/s
- Skalárna cesta `decay_all`: 0.05 ns/slot, priepustnosť 20125.91 M op/s (kompilátor automaticky vektorizuje; obe cesty sú obmedzené šírkou pásma vyrovnávacej pamäte L1)
- Konštantná pamäťová záťaž: 34816 B
