# heavy_keeper

Rastreador de claves de uso frecuente en memoria residente para entornos `no_std` que implementa el algoritmo de decaimiento exponencial de HeavyKeeper.

Almacena huellas y recuentos en una tabla de cubetos SoA de tamaño fijo, combinada con un heap mínimo acotado para mantener el Top-K; las escrituras de claves frías no generan asignaciones en el heap.

Admite aceleración de decaimiento por lotes y estimación por lotes mediante [fearless_simd](https://crates.io/crates/fearless_simd); el cálculo de hash utiliza [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Características

- Ocupación de memoria fija: la tabla de cubetos almacena `fp_li` y `count_li` de forma separada; la capacidad de la tabla y los slots del Top-K se determinan en el momento de la creación
- Decaimiento exponencial: la probabilidad de decaimiento se calcula mediante una tabla de búsqueda de coma fija en tiempo de compilación; incluye una fuente pseudoaleatoria determinista `xorshift64*` integrada; sin operaciones de coma flotante en tiempo de ejecución
- Cero asignaciones para claves frías: solo se asigna una copia de los bytes de la clave cuando la clave entra o reemplaza una entrada en el heap mínimo acotado
- Vectorización portable: ejecuta el decaimiento por lotes a la mitad de vida y la estimación de frecuencia por lotes mediante `fearless_simd`; al desactivar `std`, se devuelve automáticamente a la implementación escalar
- Cero código inseguro: escrito íntegramente en Rust seguro; los parámetros fuera de rango se ajustan automáticamente; no se disparan pánicos

## Demostración de uso

```rust
use heavy_keeper::HeavyKeeper;

fn main() {
  let mut tracker = HeavyKeeper::with_k(3);

  for _ in 0..50 {
    tracker.record(b"hot:home");
  }
  for _ in 0..30 {
    tracker.record(b"hot:search");
  }
  for _ in 0..15 {
    tracker.record(b"hot:profile");
  }
  for i in 0..200u32 {
    let key = format!("cold:{i}");
    tracker.record(key.as_bytes());
  }

  // Imprime la capacidad fija de la tabla, el umbral del heap y el valor de estimación de una sola clave
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Estima por lotes un conjunto de hashes precalculados
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Imprime las claves de uso frecuente en orden descendente de recuento
  println!("top_li        : {:?}", tracker.top_li());

  // Aplica el decaimiento global a la mitad de vida y limpia para reutilizar
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Descripción de la interfaz

- `HeavyKeeper::new(k, width, depth)`: crea un rastreador con el límite de Top-K, el ancho de cubeto y el número de filas especificados; el ancho y las filas se ajustan automáticamente, y el ancho se redondea al alza a la potencia de dos más cercana
- `HeavyKeeper::with_k(k)`: crea un rastreador con la configuración de residencia en L1 predeterminada
- `record(key)`: calcula el hash y registra una aparición de la clave, devolviendo la frecuencia estimada actual
- `record_with_hash(hash, key)`: registra una aparición de la clave con un hash precalculado; solo accede al heap mínimo cuando la clave podría entrar en el Top-K
- `record_hash(hash)`: solo actualiza los recuentos de la tabla de cubetos, sin tocar el heap del Top-K
- `estimate(key)`: devuelve la frecuencia estimada actual de la clave
- `estimate_hash(hash)`: devuelve la frecuencia estimada a partir de un hash precalculado
- `estimate_batch(hash_li, out)`: estimación vectorizada por lotes de la frecuencia de hashes dentro de un rango de prefijo común
- `decay_all()`: utiliza `fearless_simd` para desplazar a la derecha (dividir por dos) los recuentos de cubetos y del Top-K en su totalidad, y elimina las entradas que quedan en cero
- `decay_all_scalar()`: implementación escalar de referencia del decaimiento global a la mitad de vida, usada para verificación cruzada
- `top_li()`: devuelve un slice de claves de uso frecuente y sus recuentos ordenados por frecuencia estimada en orden descendente
- `min_top_count()`: devuelve el recuento mínimo del heap mínimo lleno; devuelve cero cuando el heap no está lleno o el límite es cero
- `clear()`: limpia la tabla de cubetos, el Top-K y el estado de la fuente pseudoaleatoria
- `memory_bytes()`: devuelve la capacidad fija en bytes de la tabla de cubetos y los slots del Top-K, excluyendo el contenido de longitud variable en bytes de las claves de uso frecuente retenidas
