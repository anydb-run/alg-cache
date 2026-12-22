# s3fifo

En S3-FIFO-minnescach med en enda tråd, som debiteras baserat på bytevikt och är motståndskraftig mot skanningsföroreningar.

Baserad på S3-FIFO:s treköstruktur (small-kön absorberar engångssekventiella skanningar, main-kön behåller populära poster med hög åtkomstfrekvens och ghost-kön registrerar sammanfattningar av poster som flyttats ut från small för att möjliggöra direkt uppgradering vid återåtkomst) upprätthålls den totala byteanvändningen strikt inom gränsen vid både skrivning och borttagning. Internt används en enkel hashindexering, en invasiv dubbellänkad kö och återanvändning av platser för att undvika kloning av nycklar och upprepade hashberäkningar på de populära vägarna.

## Användningsexempel

```rust
use s3fifo::S3Fifo;

fn main() {
  // Skapa en cache med en övre gräns på 1000 byte (small-kön cirka 100 byte, main-kön cirka 900 byte).
  let mut cache = S3Fifo::new(1000);

  // Skriv in populära poster och öka deras åtkomstfrekvens via get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek läser endast värdet utan att öka åtkomstfrekvensen.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // En enskild sekventiell skanning fyller small-kön utan att flytta ut populära poster från main-kön.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Minska budgeten under körning; överskottet tas omedelbart bort enligt policy.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Ta bort poster manuellt och rensa cachen.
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

## Gränssnittsbeskrivning

- `S3Fifo::new`: Skapar en cacheinstans med en angiven maximal bytebudget (minst 1 byte).
- `max_byte` och `used_byte`: Hämtar den aktuella budgetgränsen respektive antalet använda byte.
- `len` och `is_empty`: Hämtar antalet befintliga poster respektive om cachen är tom.
- `set_max_byte`: Justerar bytebudgeten dynamiskt och tar omedelbart bort poster som överskrider den nya gränsen.
- `get` och `peek`: Läser ett cachevärde; `get` ökar frekvensräkningen medan `peek` inte påverkar borttagningsstatusen.
- `insert`: Skriver in eller skriver över en post med en explicit `weight_byte`; om en enskild post överskrider gränsen tas den gamla nyckeln bort och `false` returneras.
- `remove` och `clear`: Tar bort en specifik nyckel och frigör dess byteantal, eller rensar alla poster och ghost-poster.

## Beroenden

- [ihash](https://crates.io/crates/ihash)
