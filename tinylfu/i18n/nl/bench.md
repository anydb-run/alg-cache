## Prestatiemetingen

De testomgeving is Apple M2 Max, gemeten met het `bench`-configbestand (geoptimeerd voor volledige koppeling); voor alle paden is de deterministische verificatiefingerprint van de resultaten consistent.

- `record_hash`: 8,24 ns/op, doorvoer 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, doorvoer 210,72 M op/s
- `admit_hash`: 8,46 ns/op, doorvoer 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, doorvoer 324,28 M op/s
- `reset` vectorpad: 3310,53 ns/op
- `reset` scalarpad: 3366,95 ns/op (verbetering van ongeveer 1,02×, hoofdzakelijk beperkt door geheugenschrijfbreedte)
- Vast geheugengebruik: 196608 B
