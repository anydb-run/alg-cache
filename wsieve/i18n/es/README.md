# wsieve

Biblioteca de caché compacta con doble límite (número de entradas y peso total) basada en el algoritmo de descarte SIEVE (NSDI 2024), con soporte para `no_std` y `alloc`.

Internamente utiliza un único arreglo de ranuras para almacenar claves, valores, pesos, marcas de acceso y enlaces de cola, junto con `HashTable<u32>` de [hashbrown](https://crates.io/crates/hashbrown) e `IHasher` de [ihash](https://crates.io/crates/ihash) para indexar las ranuras. Cada clave se almacena solo una vez; un acierto de lectura solo establece el flag `visited` sin mover nodos de la lista enlazada; el cursor de descarte `hand` barre desde el extremo más antiguo hacia el más reciente, otorgando una segunda oportunidad a las entradas ya visitadas.

## Evaluación de rendimiento

El entorno de evaluación es Apple M2 Max, usando el perfil de configuración `bench` (optimizado para enlazado completo), comparando contra LRU de lista enlazada bidireccional sobre la misma tabla hash subyacente, con distribución de Zipf (espacio de claves ocho veces la capacidad, doscientas mil operaciones).

- Capacidad 4096, límite de peso 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), tasa de fallo 23,39 %
  - LRU: 11,84 ns/op (84,44 Mops/s), tasa de fallo 26,88 %
  - Ratio de tiempo: 1,00×, reducción de la tasa de fallo en 3,49 puntos porcentuales
- Capacidad 16384, límite de peso 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), tasa de fallo 24,42 %
  - LRU: 12,36 ns/op (80,90 Mops/s), tasa de fallo 25,40 %
  - Factor de aceleración: 1,06×, reducción de la tasa de fallo en 0,98 puntos porcentuales

## Características

- Mantiene estrictamente el doble invariante `len() <= max_entry()` y `weight() <= max_weight()`
- El constructor rechaza límites cero y tope de entradas que exceda `u32::MAX`; la escritura o actualización rechaza pesos que excedan `max_weight`, y en caso de fallo no modifica el estado existente de la caché
- Cero reordenamiento de listas enlazadas y cero asignaciones adicionales en el montón en la ruta de acierto; admite consultas con claves por referencia
- Interfaz de escritura con callback `insert_on_evict` que evita la asignación de `Vec` en la ruta de expulsión de alta frecuencia
- Admite entradas de peso cero, sujetas igualmente al límite de entradas
- Reutilización de memoria mediante una lista enlazada de huecos libres; `shrink_to_fit` puede recuperar huecos vacíos de cola y comprimir el índice
- Implementación en Rust completamente segura, sin bloques `unsafe`

## Demostración de uso

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Marca page:1 como visitada; durante el barrido de expulsión se le concede una segunda oportunidad.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Tras insertar page:4, el peso total supera el límite (1200 > 1024) y se expulsa la no visitada page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Una escritura que exceda el límite de peso se rechaza y no modifica las entradas existentes.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Descripción de la interfaz

- `WSieve`: cuerpo principal de la caché
  - Construcción y estado: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Consulta: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Escritura y eliminación: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: resultado de retorno de `insert`, que incluye `replaced` y `evicted_li`
- `Iter`: iterador que recorre las entradas residentes de más reciente a más antigua, sin modificar las marcas de acceso
- `Error`: enumeración de errores (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementa `Display` y `core::error::Error`
