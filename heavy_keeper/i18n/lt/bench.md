## Našumo vertinimas

Vertinimo aplinka – Apple M2 Max, naudojant `bench` konfigūracijos failą (optimizavimas, kai įjungtas pilnas susiejimas). Visi keliai patvirtinti – deterministinių rezultatų kontrolinės žymos sutampa.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, našumas 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, našumas 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, našumas 404.99 M op/s
- `decay_all` vektorinis kelias: 0.05 ns/slot, našumas 19786.60 M op/s
- `decay_all` skaliarinis kelias: 0.05 ns/slot, našumas 20125.91 M op/s (kompiliatoriaus automatinė vektorizacija; abu keliai apriboti pirmojo lygio talpyklos pralaidumu)
- Pastovus atminties naudojimas: 34816 B
