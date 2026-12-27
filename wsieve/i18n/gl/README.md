# wsieve

Biblioteca de caché compacta con dobre límite (número de entradas e peso total) baseada no algoritmo de descarte SIEVE (NSDI 2024), con soporte para `no_std` e `alloc`.

Internamente emprega un único vector de *slots* para almacenar chaves, valores, pesos, marcas de acceso e ligazóns de fila, en combinación coa `HashTable<u32>` de [hashbrown](https://crates.io/crates/hashbrown) e o `IHasher` de [ihash](https://crates.io/crates/ihash) para indexar os *slots*. Cada clave só se almacena unha vez; un acerto de lectura só pon o bit `visited`, sen mover nós da lista encadeada; o cursor de descarte `hand` escaneira da entrada máis antiga á máis recente, ofrecendo unha segunda oportunidade ás entradas xa accesadas.

## Avaliación de rendemento

O entorno de avaliación é Apple M2 Max, empregando o perfil de compilación `bench` (optimización cunha ligazón completa), comparando cun LRU de lista encadeada bidireccional coa mesma táboa hash subxacente baixo unha distribución de Zipf (espazo de chaves oito veces a capacidade, dous centos mil operacións).

- Capacidade 4096, límite de peso 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), taxa de non acerto 23,39 %
  - LRU: 11,84 ns/op (84,44 Mops/s), taxa de non acerto 26,88 %
  - Ratio de tempo: 1,00 veces, redución da taxa de non acerto de 3,49 puntos porcentuais
- Capacidade 16384, límite de peso 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), taxa de non acerto 24,42 %
  - LRU: 12,36 ns/op (80,90 Mops/s), taxa de non acerto 25,40 %
  - Factor de aceleración: 1,06 veces, redución da taxa de non acerto de 0,98 puntos porcentuais

## Características

- Manter estritamente as dobles invariantes `len() <= max_entry()` e `weight() <= max_weight()`
- A construción rexeita límites nulos e tectos de entradas que superan `u32::MAX`; a escritura ou actualización rexeita pesos que superan `max_weight`, e en caso de fallo non modifica o estado da caché existente
- O camiño de acerto non reordena a lista encadeada nin realiza asignacións adicionais no montón; soporta consultas con chaves prestadas
- Ofrece a interface de escritura por callback `insert_on_evict`, que evita a asignación dunha `Vec` no camiño de descarte de alta frecuencia
- Soporta entradas de peso cero, aínda así suxeitas ao límite de entradas
- Reutiliza memoria a través dunha lista encadeada de *slots* libres; `shrink_to_fit` pode recuperar *slots* baleiros ao final e comprimir a indexación
- Implementación en Rust puramente segura, sen ningunha `unsafe`

## Demostración de uso

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Marca page:1 como acedido; o escaneo de descarte resérvalle unha segunda oportunidade.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Despois de inserir page:4, o peso total supera o límite (1200 > 1024) e descártese a non accesada page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // A escritura que supera o límite de peso rexeitase e non altera as entradas existentes.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Descrición da interface

- `WSieve`: o corpo da caché
  - Construción e estado: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Consultas: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Escritura e borrado: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: resultado devolto por `insert`, inclúe `replaced` e `evicted_li`
- `Iter`: un iterador que percorre as entradas residentes en orde da máis recente á máis antiga, sen modificar as marcas de acceso
- `Error`: enumeración de erros (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementa `Display` e `core::error::Error`
