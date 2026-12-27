# wsieve

Biblioteca de memòria cau compacta amb doble límit (nombre d'entrades i pes total) basada en l'algoritme d'eliminació SIEVE (NSDI 2024), compatible amb `no_std` i `alloc`.

Internament utilitza una única matriu de ranures per emmagatzemar claus, valors, pesos, indicadors d'accés i enllaços de cua, amb `HashTable<u32>` de [hashbrown](https://crates.io/crates/hashbrown) i `IHasher` de [ihash](https://crates.io/crates/ihash) per indexar les ranures. Cada clau només s'emmagatzema una vegada; un encert de lectura només posiciona el bit `visited` sense moure cap node de la llista enllaçada; el cursor d'eliminació `hand` escaneja des de l'extrem més antic cap al més recent, oferint una segona oportunitat a les entrades que ja han estat accedides.

## Avaluació del rendiment

L'entorn d'avaluació és un Apple M2 Max, amb el fitxer de configuració `bench` (optimitzat en activar l'enllaç complet); es compara sota una distribució de Zipf (espai de claus vuit vegades la capacitat, dues-cents mil operacions) amb un LRU de llista enllaçada bidireccional que utilitza la mateixa taula de hash subacent.

- Capacitat 4096, límit de pes 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), taxa d'encerts erronis 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s
  - Relació de temps: 1.00 vegades, la taxa de fallada disminueix 3.49 punts percentuals
- Capacitat 16384, límit de pes 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), taxa de fallada 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), taxa de fallada 25.40%
  - Relació d'acceleració: 1.06 vegades, la taxa de fallada disminueix 0.98 punts percentuals

## Característiques

- Manté estrictament el doble invariant `len() <= max_entry()` i `weight() <= max_weight()`
- El constructor rebutja límits a zero i límits d'entrades que superin `u32::MAX`; l'escriptura o actualització rebutja pesos que superin `max_weight`, i en cas d'error no modifica l'estat existent de la memòria cau
- El camí d'encert no fa cap reordenació de llistes encadenades ni cap assignació addicional de muntanya; admet consulta amb clau per referència
- Proporciona una interfície d'escriptura per callback `insert_on_evict` que evita assignar un `Vec` al camí d'eliminació de alta freqüència
- Admet entrades de pes zero, sotmeses al límit d'entrades
- Reutilitza memòria mitjançant una llista encadenada de ranures lliures; `shrink_to_fit` recupera les ranures buides de la cua i comprimeix l'índex
- Implementació en Rust totalment segura, sense cap `unsafe`

## Demostració d'ús

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Marca page:1 com a visitada, reservant-ne una segona oportunitat durant l'escaneig d'eliminació.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Després d'insertar page:4, el pes total supera el límit (1200 > 1024); s'elimina la no visitada page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Les escriptures que superen el límit de pes es rebutxen sense modificar les entrades existents.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Descripció de la interfície

- `WSieve`: cos de la memòria cau
  - Construcció i estat: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Consulta: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Escriptura i eliminació: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: resultat de retorn d'`insert`, que inclou `replaced` i `evicted_li`
- `Iter`: iterador que recorre les entrades residents de les més recents a les més antigues, sense modificar les marques d'accés
- `Error`: enum d'errors (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementa `Display` i `core::error::Error`
