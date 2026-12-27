## Evaluare performanță

Mediul de testare este Apple M2 Max, măsurat efectiv cu fișierul de configurare `bench` (optimizat la activarea linkării complete); toate căile au trecut validarea rezultatelor deterministe, cu amprente identice.

- `record_hash`: 8,24 ns/op, debit 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, debit 210,72 M op/s
- `admit_hash`: 8,46 ns/op, debit 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, debit 324,28 M op/s
- `reset`, cale vectorială: 3310,53 ns/op
- `reset`, cale scalară: 3366,95 ns/op (îmbunătățire de circa 1,02 ori, limitată în principal de lățimea de bandă de scriere a memoriei)
- Ocupare constantă a memoriei: 196608 B
