## Prestasjonsmåling

Testmiljøet er Apple M2 Max. Målingane er utførte med `bench`-konfigurasjonsfila (med optimalisering ved full lenking). Alle banar er validerte, og deterministiske fingeravtrykk samsvarar.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, gjennomstrøyming 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, gjennomstrøyming 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, gjennomstrøyming 404.99 M op/s
- `decay_all`-vektorbane: 0.05 ns/slot, gjennomstrøyming 19786.60 M op/s
- `decay_all`-skalarbane: 0.05 ns/slot, gjennomstrøyming 20125.91 M op/s (kompilatoren vektoriserer automatisk; begge er avgrensa av bandbreidda til L1-cacheen)
- Konstant minnebruk: 34816 B
