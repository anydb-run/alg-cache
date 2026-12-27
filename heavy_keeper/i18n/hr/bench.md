## Procjena performansi

Okruženje za testiranje: Apple M2 Max, s konfiguracijskom datotekom `bench` (optimizirano pri potpunoj poveznici). Sve su staze prošle provjeru determinističkih rezultata s podudarnim digitalnim otiskom.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, propusnost 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, propusnost 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, propusnost 404.99 M op/s
- Vektorska staza `decay_all`: 0.05 ns/slot, propusnost 19786.60 M op/s
- Skalarna staza `decay_all`: 0.05 ns/slot, propusnost 20125.91 M op/s (kompilator automatski vektorizira; obje staze ograničene su propusnošću L1 predmemorije)
- Stalna potrošnja memorije: 34816 B
