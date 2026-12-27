## Avaliación do rendemento

O entorno de avaliación é Apple M2 Max, con medicións reais mediante o perfil `bench` (con optimización activada para a ligazón completa); todos os camiños superaron a verificación de consistencia mediante o hash de resultados deterministas.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, rendemento 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, rendemento 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, rendemento 404.99 M op/s
- Camiño vectorial de `decay_all`: 0.05 ns/slot, rendemento 19786.60 M op/s
- Camiño escalar de `decay_all`: 0.05 ns/slot, rendemento 20125.91 M op/s (o compilador vectorízao automaticamente; ambos están limitados polo ancho de banda da caché de primeiro nivel)
- Consumo constante de memoria: 34816 B
