## Ydeevneprøving

Prøvemiljøet er Apple M2 Max, og målingerne er udført med `bench`-profilen (optimeret til fuld linkning). Alle stier er verificeret, og de deterministiske resultatfingeraftryk er konsistente.

- `record_hash`: 8,24 ns/op, gennemstrømning 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, gennemstrømning 210,72 M op/s
- `admit_hash`: 8,46 ns/op, gennemstrømning 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, gennemstrømning 324,28 M op/s
- `reset` vektorsti: 3310,53 ns/op
- `reset` skalarsti: 3366,95 ns/op (forbedring på ca. 1,02x, hovedsageligt begrænset af båndbredde for hukommelsesskrivning)
- Konstant hukommelsesforbrug: 196608 B
