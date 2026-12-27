# tinylfu

Filtro de admisión por frecuencia TinyLFU de memoria constante, basado en un Count-Min Sketch, un filtro de Bloom guardián y una atenuación periódica por mitades; intercepta el tráfico de una sola pasada con un consumo de memoria mínimo y mejora la tasa de acierto de la caché.

Compatible con entornos sin std; la atenuación por mitades y el borrado se aceleran mediante instrucciones vectoriales de [fearless_simd](https://crates.io/crates/fearless_simd), el hash de claves originales lo proporciona [ihash](https://crates.io/crates/ihash) y todo el flujo está libre de código inseguro.

${ ./bench.md }

## Ejemplo de uso

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inicializa el filtro para unos 1024 elementos activos.
  let mut filter = TinyLfu::new(1024);

  // Registra varias veces una clave caliente y una vez una clave fría.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Consulta la estimación de frecuencia de un único elemento.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Admite solo si la frecuencia candidata es estrictamente superior a la del elemento eliminado.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Registra y consulta por lotes claves pre-hacheadas.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Reduce a la mitad el boceto mediante instrucciones vectoriales y borra el filtro guardián.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Documentación de la interfaz

- `TinyLfu::new`: deduce automáticamente el ancho del boceto, el ancho en bits del guardián y el umbral de atenuación a partir de la escala prevista de claves calientes.
- `TinyLfu::with_params`: especifica explícitamente el ancho del boceto, el ancho en bits del guardián y el umbral de atenuación; redondea automáticamente hacia arriba a una potencia de dos y gestiona de forma segura valores nulos o extremadamente pequeños. Si el ancho del guardián es cero se omite el filtrado guardián; si el umbral es cero se desactiva la atenuación automática por mitades.
- `record_hash`, `record_key`: registran una visita única y devuelven la estimación de frecuencia actual tras el saturado.
- `record_batch`: registra por lotes claves pre-hacheadas y, en intervalos donde no se activa la ventana de atenuación, sigue la ruta rápida entrelazada.
- `estimate_hash`, `estimate_key`: consultan la estimación de frecuencia actual de un único elemento.
- `estimate_batch`: consulta por lotes, de forma entrelazada, las estimaciones de frecuencia del prefijo superpuesto de dos slices.
- `admit_hash`, `admit_key`: devuelven true si la frecuencia candidata es estrictamente superior a la del elemento eliminado.
- `reset`: reduce a la mitad todos los contadores del boceto mediante instrucciones vectoriales, borra el filtro guardián y reduce a la mitad el recuento de muestreo.
- `clear`: borra el boceto, el filtro guardián y el recuento de muestreo.
- `memory_bytes`: devuelve el número de bytes de memoria del montón ocupados por el boceto y el búfer del guardián.

## Puntos clave del diseño

- El conteo de frecuencias emplea contadores saturados de cuatro bits, con un límite fijo de quince, para evitar que las claves calientes monopolicen el sistema durante largo tiempo y mantener un consumo de memoria mínimo.
- Cada bloque de ocho bytes agrupa cuatro filas de contadores; una consulta o actualización única afecta a la misma línea de caché y, simultáneamente, se expone como un array de bytes contiguo para facilitar la reducción por mitades mediante vectores.
- El filtro guardián intercepta las claves que aparecen por primera vez para evitar que los datos de una única pasada contaminen el boceto principal, y se borra simultáneamente durante la reducción por mitades.
- La característica `std` está activada por defecto para detectar dinámicamente el conjunto de instrucciones vectoriales; al desactivar las características por defecto, se vuelve a una ruta escalar puramente segura, garantizando la compatibilidad total con entornos sin std.
