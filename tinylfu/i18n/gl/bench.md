## Avaliación de rendemento

O entorno de avaliación é Apple M2 Max. As medicións reais fanse co perfil de configuración `bench` (optimización para ligazón completa activada); todos os camiños superaron a validación da pegada dos resultados deterministas.

- `record_hash`: 8.24 ns/op, rendemento de 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, rendemento de 210.72 M op/s
- `admit_hash`: 8.46 ns/op, rendemento de 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, rendemento de 324.28 M op/s
- Camiño vectorial de `reset`: 3310.53 ns/op
- Camiño escalar de `reset`: 3366.95 ns/op (mellora de aproximadamente 1.02 veces, limitado principalmente polo ancho de banda de escritura de memoria)
- Consumo de memoria constante: 196608 B
