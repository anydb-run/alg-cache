## Ytelsesbenchmarking

Testmiljøet er Apple M2 Max, målt med `bench`-konfigurasjonsfil (optimalisert ved fullt linking). Alle stier har gjennomgått deterministisk fingeravtrykksverifisering med konsistente resultater.

- `record_hash`: 8,24 ns/op, gjennomstrømning 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, gjennomstrømning 210,72 M op/s
- `admit_hash`: 8,46 ns/op, gjennomstrømning 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, gjennomstrømning 324,28 M op/s
- `reset` vektorsti: 3310,53 ns/op
- `reset` skalarsti: 3366,95 ns/op (forbedring på ca. 1,02×, hovedsakelig begrenset av minneskrivebandbredde)
- Konstant minnebruk: 196608 B
