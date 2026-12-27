## Errendimendu-ebaluazioa

Ebaluazio-ingurunea Apple M2 Max da; `bench` konfigurazio-fitxategia erabiliz (lotura osoak gaituta optimizatuta) neurtua da, eta bide guztiek emaitza deterministeen egiaztapen-fingerprintak bat datozte.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, fluxua 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, fluxua 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, fluxua 404.99 M op/s
- `decay_all` bide bektoriala: 0.05 ns/slot, fluxua 19786.60 M op/s
- `decay_all` bide eskalarra: 0.05 ns/slot, fluxua 20125.91 M op/s (konpiladoreak bektorializazio automatikoa egiten du; biak lehen mailako cachearen bandazabaleraren muga dute)
- Memoria-erabilera konstantea: 34816 B
