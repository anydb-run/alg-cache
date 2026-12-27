## Asesu perfformiad

Yr amgylchedd asesu yw Apple M2 Max; mesuriwyd y rhifau gan ddefnyddio'r ffeil gosodiadau `bench` (optimeiddigedig ar gyfer cysylltiadau llawn), a gwnaed pob llwybr basio gwerthusiad canlyniadau pendant gyda ffingrigau cyson.

- `record_hash`: 8.24 ns/op, cynnyrch 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, cynnyrch 210.72 M op/s
- `admit_hash`: 8.46 ns/op, cynnyrch 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, cynnyrch 324.28 M op/s
- Llwybr fector `reset`: 3310.53 ns/op
- Llwybr sgalar `reset`: 3366.95 ns/op (gwellhad o tua 1.02 gwaith, yn bennaf wedi'i gyfyngu gan ledled band ysgrifennu cof)
- Defnydd cof cyson: 196608 B
