## Prestandatester

Testmiljön är Apple M2 Max. Mätningarna genomfördes med konfigurationsfilen `bench` (med optimering vid full länkning), och alla sökvägar verifierades mot deterministiska kontrollsummor med samstämmiga fingeravtryck.

- `record_hash`: 8,24 ns/op, genomströmning 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, genomströmning 210,72 M op/s
- `admit_hash`: 8,46 ns/op, genomströmning 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, genomströmning 324,28 M op/s
- `reset` vektorbanan: 3310,53 ns/op
- `reset` skalarbanan: 3366,95 ns/op (förbättring med ca 1,02 gånger, huvudsakligen begränsad av minnens skrivbandbredd)
- Konstant minnesanvändning: 196608 B
