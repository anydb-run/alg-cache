## Merjenje zmogljivosti

Testno okolje je Apple M2 Max, merjeno s konfiguracijsko datoteko `bench` (optimizirano za polno povezovanje); vse poti so preverjene – deterministični rezultati in prsti se ujemajo.

- `record_hash`: 8,24 ns/op, p99 9,58 ns, pretok 121,35 M op/s
- `estimate_hash`: 4,70 ns/op, p99 4,77 ns, pretok 212,62 M op/s
- `estimate_batch`: 2,47 ns/op, p99 2,60 ns, pretok 404,99 M op/s
- Vektorska pot `decay_all`: 0,05 ns/slot, pretok 19786,60 M op/s
- Skalarna pot `decay_all`: 0,05 ns/slot, pretok 20125,91 M op/s (kompilator samodejno vektorizira; obe poti sta omejeni s pasovno širino predpomnilnika prve ravni)
- Stalna poraba pomnilnika: 34816 B
