## Merjenja zmogljivosti

Merjeno v okolju Apple M2 Max s konfiguracijsko datoteko `bench` (optimizacija za polno povezovanje); vse poti so preverjene z determinističnimi rezultati in enakovrednimi prstnimi odtiski.

- `record_hash`: 8,24 ns/op, pretok 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, pretok 210,72 M op/s
- `admit_hash`: 8,46 ns/op, pretok 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, pretok 324,28 M op/s
- `reset` – vektorska pot: 3310,53 ns/op
- `reset` – skalarna pot: 3366,95 ns/op (izboljšava približno 1,02-kratna, omejena predvsem s pasovno širino pomnilniškega zapisa)
- Stalna poraba pomnilnika: 196608 B
