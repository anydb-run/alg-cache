## Veiktspējas novērtējums

Novērtējuma vide ir Apple M2 Max; reālos testos izmantots `bench` konfigurācijas fails (optimizācija ar pilnu saiti iespējotu), un visi ceļi ir pārbaudīti — deterministisku rezultātu verifikācijas identifikatori sakrīt.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, caurlaides spēja 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, caurlaides spēja 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, caurlaides spēja 404.99 M op/s
- `decay_all` vektoru ceļš: 0.05 ns/slot, caurlaides spēja 19786.60 M op/s
- `decay_all` skalārais ceļš: 0.05 ns/slot, caurlaides spēja 20125.91 M op/s (kompilators automātiski veic vektorizāciju; abus ierobežo L1 kešatmiņas joslas platums)
- Konstanta atmiņas aizņemtā tilpuma: 34816 B
