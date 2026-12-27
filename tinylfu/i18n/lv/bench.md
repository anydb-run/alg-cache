## Veiktspējas novērtējums

Novērtējuma vide ir Apple M2 Max, izmantojot `bench` konfigurācijas failu (optimizēts, iekļaujot pilno saiti) pēc faktiskiem testiem; visi ceļi ir apstiprināti ar deterministisku rezultātu pārbaudes summu.

- `record_hash`: 8.24 ns/op, caurlaides spēja 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, caurlaides spēja 210.72 M op/s
- `admit_hash`: 8.46 ns/op, caurlaides spēja 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, caurlaides spēja 324.28 M op/s
- `reset` vektoru ceļš: 3310.53 ns/op
- `reset` skalārais ceļš: 3366.95 ns/op (apmēram 1,02 reizes ātrāk, galvenokārt ierobežots ar atmiņas pierakstīšanas joslas platumu)
- Nemainīgais atmiņas patēriņš: 196608 B
