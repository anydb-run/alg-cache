# s3fifo

Memòria cau monofil d’S3-FIFO amb comptabilitat per pes en bytes i resistència a la contaminació per escaneig.

Basat en l’estructura de tres cues d’S3-FIFO (la cua small absorbeix escaneigs seqüencials puntuals, la cua main conserva les entrades calentes d’alta freqüència i la cua ghost registra els resums de les entrades expulsades de small per permetre una promoció directa en nous accessos), manté estrictament el consum total de bytes dins del límit durant les escriptures i les expulsions. Internament utilitza un índex de hash únic, cues dobles vinculades invasives i reutilització de ranures, cosa que evita la clonació de claus i els càlculs de hash repetits en els camins crítics.

## Exemple d’ús

```rust
use s3fifo::S3Fifo;

fn main() {
  // Crea una memòria cau amb un límit de 1000 bytes (la cua small ocupa uns 100 bytes i la cua main, uns 900).
  let mut cache = S3Fifo::new(1000);

  // Escriu entrades calentes i augmenta-ne la freqüència d’accés mitjançant get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek només llegeix el valor i no augmenta la freqüència d’accés.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Un escaneig seqüencial únic omple la cua small sense expulsar les entrades calentes de main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Redueix el pressupost durant l’execució; les parts que el superin s’expulsen immediatament segons l’estratègia.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Suprimeix activament entrades i buida la memòria cau.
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

## Descripció de la interfície

- `S3Fifo::new`: crea una instància de memòria cau amb un pressupost màxim de bytes especificat (el mínim és 1 byte).
- `max_byte` i `used_byte`: consulten el límit màxim actual del pressupost i els bytes ocupats.
- `len` i `is_empty`: consulten el nombre actual d’entrades actives i si la memòria cau està buida.
- `set_max_byte`: ajusta dinàmicament el pressupost de bytes i expulsa immediatament les entrades que el superin.
- `get` i `peek`: llegeixen el valor de la memòria cau; `get` incrementa el recompte de freqüència, mentre que `peek` no modifica l’estat d’expulsió.
- `insert`: escriu o substitueix una entrada segons el `weight_byte` especificat; si una sola entrada supera el límit, suprimeix la clau antiga i retorna `false`.
- `remove` i `clear`: eliminen una clau especificada i alliberen els bytes corresponents, o bé buiden totes les entrades i els registres de ghost.

## Dependències

- [ihash](https://crates.io/crates/ihash)
