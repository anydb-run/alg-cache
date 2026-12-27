## Unumdorlik baholash

Baholash muhiti — Apple M2 Max. `bench` sozlamalar fayli (to'liq bog'lashda optimallashtirish yoqilgan) bilan amaliy o'lchov o'tkazildi. Barcha yo'llar aniq natijalarni tekshirishda soxta xulosa bo'yicha tasdiqlandi.

- `record_hash`: 8,24 ns/op, unumdorlik 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, unumdorlik 210,72 M op/s
- `admit_hash`: 8,46 ns/op, unumdorlik 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, unumdorlik 324,28 M op/s
- `reset` vektor yo'li: 3310,53 ns/op
- `reset` skalyar yo'li: 3366,95 ns/op (tahminan 1,02 baravar oshirildi, asosan xotiraga yozish unumdorligi bilan cheklangan)
- Doimiy xotira band qilinishi: 196608 B
