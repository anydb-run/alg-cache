# s3fifo

Cache in memoria a thread singolo S3-FIFO resistente alla contaminazione da scansione, con addebito basato sul peso in byte.

Basata sulla struttura S3-FIFO a tre code (la code small assorbe le scansioni sequenziali una tantum, la code main conserva le voci hot ad alta frequenza, la code ghost registra i riassunti delle voci espulse da small per consentire una promozione diretta al riaccesso), mantiene rigorosamente il consumo totale di byte entro il limite durante scritture ed espulsioni. Utilizza internamente un indice hash singolo, code doppiamente collegate intrusive e riutilizzo degli slot, evitando clonazione di chiavi e ricalcoli hash sui percorsi hot.

## Esempio d'uso

```rust
use s3fifo::S3Fifo;

fn main() {
  // Crea una cache con un limite di 1000 byte (code small circa 100 byte, code main circa 900 byte).
  let mut cache = S3Fifo::new(1000);

  // Inserisce una voce hot e ne incrementa la frequenza di accesso tramite get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek legge solo il valore, senza incrementare la frequenza di accesso.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Una singola scansione sequenziale riempie la code small senza espellere le voci hot in main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Riduce il budget in runtime; le voci eccedenti vengono immediatamente espulse secondo la politica.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Elimina attivamente una voce e svuota la cache.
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

## Descrizione delle interfacce

- `S3Fifo::new`: crea un'istanza di cache con un budget massimo di byte specificato (limite minimo 1 byte).
- `max_byte` e `used_byte`: interrogano rispettivamente il limite attuale del budget e i byte attualmente occupati.
- `len` e `is_empty`: interrogano rispettivamente il numero attuale di voci presenti e lo stato di vuoto.
- `set_max_byte`: regola dinamicamente il budget di byte ed espelle immediatamente le voci eccedenti.
- `get` e `peek`: leggono il valore dalla cache; `get` incrementa il conteggio della frequenza, `peek` non modifica lo stato di espulsione.
- `insert`: inserisce o sovrascrive una voce con un `weight_byte` esplicito; se una singola voce supera il limite, rimuove la chiave precedente e restituisce `false`.
- `remove` e `clear`: rimuove una chiave specificata liberando i relativi byte, oppure svuota tutte le voci e le registrazioni di ghost.

## Dipendenze

- [ihash](https://crates.io/crates/ihash)
