## Asesu perfformiad

Yr amgylchedd asesu yw Apple M2 Max, wedi'i bropio gan ddefnyddio'r ffeil gosodiadau `bench` (optimeiddio gyda chysylltu llawn). Daeth pob llwybr drwy gwiriad ffrintedd canlyniadau pendant.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, trwythiant 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, trwythiant 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, trwythiant 404.99 M op/s
- Llwybr fector `decay_all`: 0.05 ns/slot, trwythiant 19786.60 M op/s
- Llwybr sgalar `decay_all`: 0.05 ns/slot, trwythiant 20125.91 M op/s (mae'r cyfieithydd yn ei vectorio'n awtomatig; mae'r ddau yn cael eu cyfyngu gan led band y cache lefel 1)
- Defnydd cof sefydlog: 34816 B
