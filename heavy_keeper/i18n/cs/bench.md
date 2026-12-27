## Testování výkonu

Testovací prostředí: Apple M2 Max, měření provedeno s konfiguračním souborem `bench` (optimalizace při zapnutém úplném propojování); všechny cesty prošly ověřením shody otisků prstů deterministických výsledků.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, propustnost 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, propustnost 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, propustnost 404.99 M op/s
- `decay_all` vektorová cesta: 0.05 ns/slot, propustnost 19786.60 M op/s
- `decay_all` skalární cesta: 0.05 ns/slot, propustnost 20125.91 M op/s (kompilátor automaticky vektorizuje; obě cesty jsou omezeny šířkou pásma L1 cache)
- Konstantní obsazenost paměti: 34816 B
