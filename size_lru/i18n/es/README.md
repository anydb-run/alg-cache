# size_lru

Almacene en caché objetos de tamaño variable según un presupuesto en bytes. LHD prioriza la expulsión de las entradas con un número esperado de aciertos por byte más bajo, basándose en los intervalos de acceso recientes y el historial de aciertos.

El almacenamiento de objetos puede usarlo para cachear metadatos o fragmentos populares. Las claves de caché deben incluir la versión del objeto y la ubicación del fragmento, para evitar leer contenido antiguo tras una escritura que lo sobrescribe.

## Uso

El código completo y ejecutable está disponible en [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Antes de la expulsión, se puede leer el valor que se va a eliminar
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Expulsando key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // Escriba otra entrada para activar la expulsión
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parámetros de tamaño

El parámetro `size` de `set` indica el número de bytes que ocupa el valor en sí. La caché añade automáticamente a cada registro un sobrecoste fijo de `ENTRY_OVERHEAD` (96 bytes) y lo incluye en el presupuesto.

Cuando un solo registro, incluido el sobrecoste, excede el presupuesto, no se escribe. Si la clave ya existe, se elimina la entrada anterior y se activa el callback.

El presupuesto solo limita el total contabilizado de las entradas. El espacio reservado por el contenedor, las tablas de estadísticas y las asignaciones de heap no declaradas afectan al consumo real de memoria. Al cachear objetos grandes, se puede facturar por fragmentos para evitar truncar longitudes que superen el rango de `u32`.

## Callback de expulsión

`OnRm` se activa antes de eliminar o expulsar un elemento, y permite leer el valor que se va a eliminar mediante `cache.peek(key)`. El callback solo recibe una referencia de solo lectura a la caché y no puede modificar su estado. Las escrituras que sobrescriben sin exceder la capacidad no activan el callback.

Si no se necesita un callback, utilice `Lhd::new(max)`. El callback por defecto `NoOnRm` no realiza ninguna acción adicional.

## Interfaz

- `Lhd::new(max)`: Crea una caché con el presupuesto de bytes especificado.
- `Lhd::with_on_rm(max, on_rm)`: Crea una caché con un callback de eliminación.
- `get(&mut self, key)`: Lee el valor y actualiza las estadísticas de aciertos.
- `peek(&self, key)`: Lee el valor sin actualizar las estadísticas de aciertos.
- `set(&mut self, key, val, size)`: Escribe o actualiza una entrada y expulsa elementos si se excede el presupuesto.
- `rm(&mut self, key)`: Elimina una entrada por clave.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Consultan o ajustan dinámicamente el presupuesto de bytes (al reducirlo, se expulsan inmediatamente elementos según LHD y se activan los callbacks `OnRm`), y consultan el número de entradas y si la caché está vacía.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Muestran la memoria libre multiplataforma (en Linux, combinan cgroup v2 y `/proc/meminfo`; en macOS, leen `host_statistics64`) y controlan el ajuste adaptativo del tamaño con límites superior e inferior, reparto equitativo por fragmentos y amortiguamiento por retardo.
- `SizeLru`: Interfaz de caché genérica, implementada tanto por `Lhd` como por `NoCache`.
- `NoCache`: Caché de operaciones nulas, que puede desactivar la caché en código genérico o usarse como referencia base.
- `ENTRY_OVERHEAD`: Constante del sobrecoste fijo de cada registro.

## Diseño

- Separa los metadatos calientes de la carga útil fría. Durante la expulsión por muestreo, solo se escanea un array de metadatos de 16 bytes por entrada, lo que reduce los fallos de línea de caché.
- El índice empaqueta un hash de 32 bits y una ranura de 32 bits en un único `u64`. La clave solo se almacena en la carga útil, lo que evita clonaciones redundantes. La sonda lineal, combinada con eliminaciones por desplazamiento hacia atrás, evita la acumulación de tumbas.
- La carga útil almacena el hash de la clave, de modo que al expulsar o mover la entrada del final no es necesario volver a escanear la ruta del objeto.
- En el arranque en frío se comparte una tabla de densidad de solo lectura. Cada categoría de antigüedad asigna, según sea necesario, arrays de aciertos, expulsiones y densidad. La degradación periódica solo procesa las categorías activadas.
- En cachés pequeñas se recorren los candidatos; en cachés grandes se realiza un muestreo aleatorio, comparando como máximo 256 entradas. Se puede detener el proceso al encontrar una densidad nula. Al ampliar una entrada existente, primero se retira del conjunto de candidatos para evitar que sea expulsada inmediatamente.

## Complejidad

Cuando la distribución del hash es uniforme y la longitud de las claves es fija, el tiempo esperado de consulta y eliminación es O(1). Si una escritura expulsa e entradas, el tiempo amortizado esperado es O(1 + e). Las claves largas también requieren contabilizar el coste del hash y de las comparaciones; los callbacks, la destrucción y las actualizaciones estadísticas periódicas también afectan a la latencia de cada operación.

El consumo de las matrices contiguas y del índice es proporcional al número máximo histórico de entradas; tras eliminarlas, se conserva la capacidad. Cada matriz estadística ocupa 16 KiB; con todas activadas, cada instancia consume un total de 672 KiB.

Depende de [fastrand](https://crates.io/crates/fastrand) para el muestreo y de [ihash](https://crates.io/crates/ihash) para calcular los hashes.

## Antecedentes

En 1966, László Bélády propuso la estrategia óptima de expulsión de caché MIN/OPT: expulsar la entrada que no se volverá a utilizar durante más tiempo. Esta estrategia requiere conocer las solicitudes futuras y no puede implementarse directamente.

En 2018, Nathan Beckmann y otros presentaron en NSDI [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), en la que modelaron la expulsión de caché como un problema de optimización destinado a maximizar el número de aciertos con una memoria fija. Estimaron el número esperado de aciertos a partir del historial de accesos, lo dividieron por el tamaño de la entrada para obtener la densidad de aciertos y, basándose en ella, seleccionaron el objeto a expulsar.
