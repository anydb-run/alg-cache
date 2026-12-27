## Performanceevaluering

Testmiljøet er Apple M2 Max; målingerne er foretaget med `bench`-konfigurationen (optimeret ved fuld linking). Alle stier er valideret via deterministiske resultater med konsistente fingeraftryk.

- `record_hash`: 8,24 ns/op, p99 9,58 ns, gennemstrømning 121,35 M op/s
- `estimate_hash`: 4,70 ns/op, p99 4,77 ns, gennemstrømning 212,62 M op/s
- `estimate_batch`: 2,47 ns/op, p99 2,60 ns, gennemstrømning 404,99 M op/s
- `decay_all` vektorsti: 0,05 ns/slot, gennemstrømning 19786,60 M op/s
- `decay_all` skalarsti: 0,05 ns/slot, gennemstrømning 20125,91 M op/s (kompilatoren vektoriserer automatisk; begge er begrænset af L1-cachebåndbredden)
- Konstant hukommelsesforbrug: 34816 B
