## Našumo vertinimas

Vertinimo aplinka – Apple M2 Max, naudojant `bench` konfigūracijos failą (optimizavimas, kai įjungtas visavertis susiejimas). Visi keliai praėjo deterministinių rezultatų patvirtinimą su sutampančiais pirmtakais.

- `record_hash`: 8.24 ns/op, našumas 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, našumas 210.72 M op/s
- `admit_hash`: 8.46 ns/op, našumas 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, našumas 324.28 M op/s
- `reset` vektorinis kelias: 3310.53 ns/op
- `reset` skaliarinis kelias: 3366.95 ns/op (padidėjimas maždaug 1.02 karto, daugiausia dėl atminties rašymo pralaidumo apribojimų)
- Pastovus atminties naudojimas: 196608 B
