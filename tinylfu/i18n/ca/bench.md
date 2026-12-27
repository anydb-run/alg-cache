## Avaluació de rendiment

L'entorn d'avaluació és un Apple M2 Max. S'ha utilitzat el fitxer de configuració `bench` (amb l'optimització d'enllaç complet activada) en proves reals; totes les vies han superat la verificació de coincidència d'empremtes de resultats deterministes.

- `record_hash`: 8.24 ns/op, throughput 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, throughput 210.72 M op/s
- `admit_hash`: 8.46 ns/op, throughput 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, throughput 324.28 M op/s
- `reset` via vectorial: 3310.53 ns/op
- `reset` via escalar: 3366.95 ns/op (augment d'aprox. 1.02 vegades, limitat principalment per la banda passant d'escriptura de memòria)
- Ocupació de memòria constant: 196608 B
