# wsieve

Libreria di cache compatta con doppia soglia (numero di elementi e peso totale) basata sull'algoritmo di evacuazione SIEVE (NSDI 2024), con supporto per `no_std` e `alloc`.

Internamente utilizza un singolo array di slot per memorizzare chiavi, valori, pesi, marcatori di accesso e collegamenti di coda, insieme alla `HashTable<u32>` di [hashbrown](https://crates.io/crates/hashbrown) e all'`IHasher` di [ihash](https://crates.io/crates/ihash) per l'indicizzazione degli slot. Ogni chiave viene memorizzata una sola volta; un hit di lettura imposta solo il flag `visited` senza spostare i nodi della lista a puntatori; il cursore di evacuazione `hand` scansiona dall'estremità più antica a quella più recente, offrendo una seconda chance agli elementi già acceduti.

## Benchmark di prestazioni

L'ambiente di test è Apple M2 Max, con il profilo `bench` (ottimizzato per il collegamento completo); il confronto è effettuato con un LRU a lista a doppio puntatore che condivide la stessa tabella hash sottostante, in una distribuzione di Zipf (spazio delle chiavi pari a 8 volte la capacità, 200 000 operazioni).

- Capacità 4096, soglia di peso 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), tasso di miss 23,39%
  - LRU: 11,84 ns/op (84,44 Mops/s), tasso di miss 26,88%
  - Rapporto di tempo: 1,00×, riduzione del tasso di miss di 3,49 punti percentuali
- Capacità 16384, soglia di peso 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), tasso di miss 24,42%
  - LRU: 12,36 ns/op (80,90 Mops/s), tasso di miss 25,40%
  - Rapporto di accelerazione: 1,06×, riduzione del tasso di miss di 0,98 punti percentuali

## Caratteristiche

- Mantiene rigorosamente i doppi invarianti `len() <= max_entry()` e `weight() <= max_weight()`
- La costruzione rifiuta limiti nulli e tetti di elementi superiori a `u32::MAX`; la scrittura o l'aggiornamento rifiuta pesi che superano `max_weight` e, in caso di fallimento, non modifica lo stato della cache esistente
- Nel percorso di hit: zero riordino della lista a catena, zero allocazioni heap aggiuntive; supporta query con chiavi prese in prestito
- Fornisce un'interfaccia di callback per la scrittura, `insert_on_evict`, per evitare l'allocazione di `Vec` nel percorso di espulsione ad alta frequenza
- Supporta elementi a peso zero, pur restando soggetti al limite massimo di elementi
- Riutilizza la memoria tramite una lista a catena di slot liberi; `shrink_to_fit` può recuperare gli slot vuoti in coda e comprimere l'indice
- Implementazione Rust puramente sicura, zero `unsafe`

## Esempio di utilizzo

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Segna page:1 come visitata, riservandole una seconda opportunità durante la scansione per l'espulsione.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Dopo l'inserimento di page:4, il peso totale supera il limite (1200 > 1024); viene espulsa la page
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Le scritture che superano il limite di peso vengono rifiutate e non modificano le voci esistenti.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Descrizione dell'interfaccia

- `WSieve`: corpo della cache
  - Costruzione e stato: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Query: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Scrittura ed eliminazione: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: risultato di ritorno di `insert`, contenente `replaced` e `evicted_li`
- `Iter`: iteratore che percorre le voci residenti in ordine dal più recente al più vecchio, senza modificare i marcatori di accesso
- `Error`: enum degli errori (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementa `Display` e `core::error::Error`
