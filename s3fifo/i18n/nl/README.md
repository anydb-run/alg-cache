# s3fifo

Een single-threaded geheugencache op basis van S3-FIFO, afgerekend op bytegewicht en bestand tegen scanvervuiling.

Gebaseerd op de driedelige S3-FIFO-rijstructuur (de small-rij absorbeert eenmalige sequentiële scans, de main-rij behoudt hot-items met hoge frequentie, en de ghost-rij registreert samenvattingen van uit small geëvicteerde items om bij herbezoek directe promotie mogelijk te maken). Bij schrijven en evictie wordt strikt gewaarborgd dat de totale bytesom niet de limiet overschrijdt. Intern wordt gebruikgemaakt van een enkele hash-index, intrusieve dubbelgelinkte rijen en slothergebruik, zodat sleutelklonering en herhaalde hashberekening op hot-paden worden vermeden.

## Gebruiksvoorbeeld

```rust
use s3fifo::S3Fifo;

fn main() {
  // Maakt een cache aan met een limiet van 1000 bytes (small-rij ca. 100 bytes, main-rij ca. 900 bytes).
  let mut cache = S3Fifo::new(1000);

  // Schrijft hot-items en verhoogt de toegangsfrequentie via get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek leest uitsluitend de waarde en verhoogt de toegangsfrequentie niet.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Een enkele sequentiële scan vult de small-rij zonder de hot-items in de main-rij te evicten.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Verkleint het budget op runtime; de overschrijding wordt onmiddellijk volgens het beleid geëvicteerd.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Verwijdert actief items en leegt de cache.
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

## Interfacebeschrijving

- `S3Fifo::new`: Maakt een cache-instantie aan met een opgegeven maximaal bytebudget (ondergrens 1 byte).
- `max_byte` en `used_byte`: Vragen de huidige budgetlimiet en het aantal bezette bytes op.
- `len` en `is_empty`: Vragen het aantal actieve items en de leegtestatus op.
- `set_max_byte`: Past het bytebudget dynamisch aan en evicteert onmiddellijk items die de limiet overschrijden.
- `get` en `peek`: Lezen de cachewaarde; `get` verhoogt de frequentieteller, `peek` wijzigt de evictiestatus niet.
- `insert`: Schrijft of overschrijft een item op basis van een expliciete `weight_byte`; overschrijdt een enkel item de limiet, dan wordt de oude sleutel verwijderd en wordt `false` geretourneerd.
- `remove` en `clear`: Verwijderen een opgegeven sleutel en vrijgemaakt het bytetelling, of legen alle items en ghost-registraties.

## Afhankelijkheden

- [ihash](https://crates.io/crates/ihash)
