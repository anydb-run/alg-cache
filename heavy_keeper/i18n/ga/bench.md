## Meastachán ar fheidhmíocht

An t-éigeantas tástála ná Apple M2 Max; úsáidtear an chomhaid chumraíochta `bench` (leis an bhfeabhsú nuair a bhíonn nascadh iomlán gníomhachtaithe). Threóir na mbealaí go léir deimhniú ar ghnáthphrintsiúpháirt chomhsheasmhach.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, toradh 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, toradh 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, toradh 404.99 M op/s
- `decay_all` bealach veicteora: 0.05 ns/slot, toradh 19786.60 M op/s
- `decay_all` bealach scálach: 0.05 ns/slot, toradh 20125.91 M op/s (veictearú uathoibríoch ag an gcomhdhéanaithe; tá an dá cheann teoranta ag leathbhanda na gcachta leibhíl 1)
- Méid cuimhne seasmhach: 34816 B
