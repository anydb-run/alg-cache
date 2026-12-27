## Avaluació de rendiment

L'entorn d'avaluació és un Apple M2 Max, mesurat amb el fitxer de configuració `bench` (amb l'optimització d'enllaç complet activada); tots els camins han passat la verificació de resultats deterministes amb empremtes digitals coincidents.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, rendiment 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, rendiment 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, rendiment 404.99 M op/s
- Camí vectorial de `decay_all`: 0.05 ns/slot, rendiment 19786.60 M op/s
- Camí escalar de `decay_all`: 0.05 ns/slot, rendiment 20125.91 M op/s (el compilador vectoritza automàticament; tots dos estan limitats per l'amplada de banda de la memòria cau de primer nivell)
- Consum de memòria constant: 34816 B
