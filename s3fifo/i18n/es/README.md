# s3fifo

Caché de memoria monohilo S3-FIFO, resistente a la contaminación por escaneo, con facturación por peso en bytes.

Basado en la estructura de tres colas de S3-FIFO (la cola small absorbe escaneos secuenciales únicos, la cola main conserva las entradas de alta frecuencia y la cola ghost registra los resúmenes expulsados de small para permitir una promoción directa en nuevos accesos), mantiene estrictamente el uso total de bytes por debajo del límite durante las escrituras y expulsiones. Internamente, utiliza un índice de hash único, colas dobles vinculadas invasivas y reutilización de ranuras, evitando la clonación de claves y los cálculos de hash redundantes en las rutas críticas.

## Ejemplo de uso

```rust
use s3fifo::S3Fifo;

fn main() {
  // Crea una caché con un límite de 1000 bytes (la cola small ocupa aproximadamente 100 bytes y la cola main, unos 900 bytes).
  let mut cache = S3Fifo::new(1000);

  // Escribe una entrada de alta frecuencia y aumenta su recuento de accesos mediante get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek solo lee el valor y no incrementa el recuento de accesos.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Un escaneo secuencial único llena la cola small sin expulsar las entradas de alta frecuencia de main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Reduce el presupuesto durante la ejecución; el exceso se expulsa inmediatamente según la política.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Elimina activamente una entrada y vacía la caché.
  let removed = cache.remove(&3);
  println!("removed key 3: {removed:?}");
  cache.clear();
  println!(
    "after clear -> empty: {}, used_byte: {}",
    cache.is_empty(),
    cache.used_byte()
  );
}
```

## Descripción de la interfaz

- `S3Fifo::new`: Crea una instancia de caché con un presupuesto máximo de bytes especificado (el mínimo es 1 byte).
- `max_byte` y `used_byte`: Consultan el límite actual del presupuesto y los bytes ya ocupados.
- `len` y `is_empty`: Consultan el número actual de entradas activas y si la caché está vacía.
- `set_max_byte`: Ajusta dinámicamente el presupuesto de bytes y expulsa inmediatamente las entradas que excedan el límite.
- `get` y `peek`: Leen el valor de la caché; `get` incrementa el recuento de frecuencia, mientras que `peek` no modifica el estado de expulsión.
- `insert`: Escribe o sobrescribe una entrada con un `weight_byte` explícito; si una sola entrada excede el límite, elimina la clave anterior y devuelve `false`.
- `remove` y `clear`: Eliminan una clave específica y liberan los bytes correspondientes, o vacían todas las entradas y los registros de ghost.

## Dependencias

- [ihash](https://crates.io/crates/ihash)
