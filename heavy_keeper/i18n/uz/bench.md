## Samaradorlik baholashi

Baholash muhiti Apple M2 Max bo'lib, `bench` konfiguratsiya fayli (to'liq ulanish yoqilganda optimallashtirilgan) yordamida amaliy sinovdan o'tkazilgan; barcha yo'llar deterministik natijalar tekshiruvidagi fingerprint mosligi tasdiqlangan.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, o'tkazish qobiliyati 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, o'tkazish qobiliyati 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, o'tkazish qobiliyati 404.99 M op/s
- `decay_all` vektor yo'li: 0.05 ns/slot, o'tkazish qobiliyati 19786.60 M op/s
- `decay_all` skalyar yo'li: 0.05 ns/slot, o'tkazish qobiliyati 20125.91 M op/s (kompilyator avtomatik vektorlashtiradi; ikkalasi ham L1 kesh tasma kengligi bilan cheklangan)
- Doimiy xotira bandligi: 34816 B
