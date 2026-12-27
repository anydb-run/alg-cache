## Evaluación de rendimiento

El entorno de evaluación es Apple M2 Max, con pruebas reales mediante el archivo de configuración `bench` (optimización al activar el enlace completo); todas las rutas han superado la verificación de coherencia de las huellas de resultados deterministas.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, rendimiento 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, rendimiento 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, rendimiento 404.99 M op/s
- `decay_all` ruta vectorial: 0.05 ns/slot, rendimiento 19786.60 M op/s
- `decay_all` ruta escalar: 0.05 ns/slot, rendimiento 20125.91 M op/s (vectorización automática del compilador; ambas rutas están limitadas por el ancho de banda de la caché L1)
- Uso de memoria constante: 34816 B
