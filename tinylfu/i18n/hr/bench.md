## Procjena performansi

Okruženje za procjenu je Apple M2 Max; stvarno mjerenje izvedeno je pomoću konfiguracijske datoteke `bench` (optimizirano pri uključenoj potpunoj poveznici), pri čemu su svi putovi prošli provjeru dosljednosti otiska determinističkih rezultata.

- `record_hash`: 8,24 ns/op, protok 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, protok 210,72 M op/s
- `admit_hash`: 8,46 ns/op, protok 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, protok 324,28 M op/s
- `reset` vektorski put: 3310,53 ns/op
- `reset` skalarni put: 3366,95 ns/op (poboljšanje od otprilike 1,02×, prvenstveno ograničeno propusnošću upisa u memoriju)
- Konstantna potrošnja memorije: 196608 B
