# s3fifo

Ein tråda minnebuffer for S3-FIFO med skanningsresistent forureining, fakturert etter bytevekt.

Basert på S3-FIFO-strukturen med tre køar (small-køen tek imot éin-gongs sekvensielle skanningar, main-køen held på høgfrekvente hot-postar, og ghost-køen registrerer samandrag av postar som er fjerna frå small-køen for å tillate direkte oppgradering ved ny tilgang), blir det totale byteforbruket strengt haldne innanfor grensa ved skriving og fjerning. Internt blir det brukt eitt enkelt hash-indeks, ein invasiv dobbeltkø og gjenbruk av slot, slik at nøkkelkloning og gjenteken hash-berekning på hot-sveiene blir unngåtte.

## Bruksempel

```rust
use s3fifo::S3Fifo;

fn main() {
  // Opprett ein buffer med ein øvre grense på 1000 byte (small-køen tek om lag 100 byte, main-køen om lag 900 byte).
  let mut cache = S3Fifo::new(1000);

  // Skriv inn ein hot-post og auk tilgangsfrekvensen med get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek les berre verdien og aukar ikkje tilgangsfrekvensen.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Éin sekvensiell skanning fyller small-køen utan å fjerne hot-postane i main-køen.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Reduserer budsjettet under køring; overskot blir straks fjerna i samsvar med strategien.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Slett postar aktivt og tøm bufferen.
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

## Grensesnittskildring

- `S3Fifo::new`: Opprettar ein bufferinstans med eit spesifisert maksimalt bytebudsjett (minstegrensa er 1 byte).
- `max_byte` og `used_byte`: Spør etter den gjeldande øvre grensa for budsjettet og talet på brukte byte.
- `len` og `is_empty`: Spør etter talet på postar som framleis finst, og om bufferen er tom.
- `set_max_byte`: Justerer bytebudsjettet dynamisk og fjernar straks postar som går over grensa.
- `get` og `peek`: Les verdien i bufferen; `get` aukar frekvenstellingen, medan `peek` ikkje endrar fjerningsstatusen.
- `insert`: Skriv inn eller overskriv ein post med den eksplisitte `weight_byte`-vekta; dersom éin post går over grensa, blir den gamle nøkkelen sletta og `false` blir returnert.
- `remove` og `clear`: Fjernar ein spesifisert nøkkel og frigjer bytetellinga, eller tømmer alle postar og ghost-postar.

## Avhengnader

- [ihash](https://crates.io/crates/ihash)
