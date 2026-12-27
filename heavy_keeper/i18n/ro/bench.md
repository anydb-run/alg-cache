## Evaluarea performanței

Mediul de evaluare este Apple M2 Max; testat cu fișierul de configurare `bench` (optimizări activate pentru legarea completă), toate căile au fost validate prin amprentele de rezultate deterministe, fiind identice.

- `record_hash`: 8,24 ns/op, p99 9,58 ns, debit 121,35 M op/s
- `estimate_hash`: 4,70 ns/op, p99 4,77 ns, debit 212,62 M op/s
- `estimate_batch`: 2,47 ns/op, p99 2,60 ns, debit 404,99 M op/s
- Calea vectorială `decay_all`: 0,05 ns/slot, debit 19786,60 M op/s
- Calea scalară `decay_all`: 0,05 ns/slot, debit 20125,91 M op/s (compilatorul a efectuat vectorizare automată; ambele sunt limitate de lățimea de bandă a cache-ului de nivel 1)
- Alocare constantă de memorie: 34816 B
