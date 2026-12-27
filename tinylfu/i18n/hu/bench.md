## Teljesítményértékelés

A tesztelési környezet Apple M2 Max, a méréseket a `bench` konfigurációs fájl (a teljes linkelés bekapcsolásával végzett optimalizálás) segítségével végeztük; az összes útvonal determinisztikus eredmény-ellenőrzéssel igazolta az ujjlenyomatok egyezését.

- `record_hash`：8,24 ns/op, átviteli sebesség 121,40 M op/s
- `estimate_hash`：4,75 ns/op, átviteli sebesség 210,72 M op/s
- `admit_hash`：8,46 ns/op, átviteli sebesség 118,20 M op/s
- `estimate_batch`：3,08 ns/op, átviteli sebesség 324,28 M op/s
- `reset` vektoros útvonal: 3310,53 ns/op
- `reset` skaláris útvonal: 3366,95 ns/op (kb. 1,02-szeres javulás; ezt főként a memória írási sávszélessége korlátozza)
- Állandó memóriaigény: 196608 B
