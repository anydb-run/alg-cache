## Teljesítményértékelés

A tesztelési környezet Apple M2 Max; a mérések a `bench` konfigurációs fájllal (teljes linkelés közbeni optimalizációval) történtek, és minden útvonal determinisztikus eredmény-ellenőrzésen esett át azonos ujjlenyomattal.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, átbocsátás 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, átbocsátás 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, átbocsátás 404.99 M op/s
- `decay_all` vektoros útvonal: 0.05 ns/slot, átbocsátás 19786.60 M op/s
- `decay_all` skaláris útvonal: 0.05 ns/slot, átbocsátás 20125.91 M op/s (a fordító automatikusan vektorizál; mindkettőt az első szintű gyorsítótár sávszélessége korlátozza)
- Állandó memóriafoglalás: 34816 B
