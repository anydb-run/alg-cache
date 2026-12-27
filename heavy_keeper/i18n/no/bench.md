## Ytelsesmåling

Målemiljøet er Apple M2 Max, målt med `bench`-konfigurasjonsfilen (med full lenketidsoptimalisering aktivert), og alle stier er verifisert med deterministiske resultater og identiske fingeravtrykk.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, gjennomstrømning 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, gjennomstrømning 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, gjennomstrømning 404.99 M op/s
- `decay_all`-vektorsti: 0.05 ns/slot, gjennomstrømning 19786.60 M op/s
- `decay_all`-skalarsti: 0.05 ns/slot, gjennomstrømning 20125.91 M op/s (kompilatoren vektoriserer automatisk, begge er begrenset av L1-båndbredden)
- Konstant minnebruk: 34816 B
