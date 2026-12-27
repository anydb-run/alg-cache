## Prestandatestning

Testmiljön är Apple M2 Max, med `bench`-konfigurationen (optimerad vid fullständig länkning). Alla sökvägar har verifierats via deterministiska resultat med konsistenta fingeravtryck.

- `record_hash`: 8,24 ns/op, p99 9,58 ns, genomströmning 121,35 M op/s
- `estimate_hash`: 4,70 ns/op, p99 4,77 ns, genomströmning 212,62 M op/s
- `estimate_batch`: 2,47 ns/op, p99 2,60 ns, genomströmning 404,99 M op/s
- `decay_all` vektorväg: 0,05 ns/slot, genomströmning 19786,60 M op/s
- `decay_all` skalärväg: 0,05 ns/slot, genomströmning 20125,91 M op/s (kompilatorn vektoriserar automatiskt; båda är bandbreddsbegränsade av L1-cachen)
- Konstant minnesanvändning: 34816 B
