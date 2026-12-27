## Evaluación de rendimiento

El entorno de evaluación es Apple M2 Max, usando el perfil de configuración `bench` (optimizado para enlazado completo) en mediciones reales; todas las rutas han verificado la consistencia de la huella del resultado determinista.

- `record_hash`: 8,24 ns/op, throughput de 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, throughput de 210,72 M op/s
- `admit_hash`: 8,46 ns/op, throughput de 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, throughput de 324,28 M op/s
- `reset`, ruta vectorial: 3310,53 ns/op
- `reset`, ruta escalar: 3366,95 ns/op (mejora de ~1,02×, limitada principalmente por el ancho de banda de escritura de memoria)
- Ocupación de memoria constante: 196608 B
