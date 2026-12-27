## Prestasjonsmåling

Testmiljøet er Apple M2 Max. Målinga er gjennomført med `bench`-konfigurasjonsfila (optimalisert ved full lenking). Alle rutene er verifiserte med deterministiske resultat og identiske fingeravtrykk.

- `record_hash`: 8.24 ns/op, gjennomstrøyming 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, gjennomstrøyming 210.72 M op/s
- `admit_hash`: 8.46 ns/op, gjennomstrøyming 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, gjennomstrøyming 324.28 M op/s
- `reset`-vektorveg: 3310.53 ns/op
- `reset`-skalarveg: 3366.95 ns/op (forbetring på omtrent 1.02 gonger, hovudsakleg avgrensa av minneskrivebandbreidd)
- Konstant minnebruk: 196608 B
