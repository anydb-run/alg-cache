## Prestatie-evaluatie

De evaluatieomgeving is Apple M2 Max, met gebruik van het `bench`-configuratiebestand (optimalisatie bij inschakeling van volledige linking). Alle paden zijn geverifieerd op consistentie van de deterministische resultaatfingerprint.

- `record_hash`: 8,24 ns/op, p99 9,58 ns, doorvoer 121,35 M op/s
- `estimate_hash`: 4,70 ns/op, p99 4,77 ns, doorvoer 212,62 M op/s
- `estimate_batch`: 2,47 ns/op, p99 2,60 ns, doorvoer 404,99 M op/s
- `decay_all` vectorpad: 0,05 ns/slot, doorvoer 19786,60 M op/s
- `decay_all` scalairpad: 0,05 ns/slot, doorvoer 20125,91 M op/s (compiler voert automatische vectorisatie uit; beide paden worden beperkt door de bandbreedte van de L1-cache)
- Constant geheugengebruik: 34816 B
