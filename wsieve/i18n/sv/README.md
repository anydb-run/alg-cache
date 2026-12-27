# wsieve

En kompakt cache-bibliotek med dubbla gränser (antal poster och total vikt) baserad på SIEVE-evikteringsalgoritmen (NSDI 2024), med stöd för `no_std` och `alloc`.

Internt använder en enda slots-arrangelist för att lagra nycklar, värden, vikter, besöksflaggor och kö-länkar, kombinerat med `HashTable<u32>` från [hashbrown](https://crates.io/crates/hashbrown) och `IHasher` från [ihash](https://crates.io/crates/ihash) för att indexera slots. Varje nyckel lagras enbart en gång; ett träffat läsbyte sätter endast `visited` utan att flytta länkad-listnoden; evikteringspekaren `hand` skannar från äldsta till nyast och ger besökta poster en andra chans.

## Prestandatester

Testmiljön är Apple M2 Max med `bench`-profilen (optimerad med fullständigt LTO). Under en Zipf-fördelning (nyckelrum åtta gånger kapaciteten, tvåhundra tusn operationer) jämförs med en dubbellänkad LRU på samma underliggande hash-tabell.

- Kapacitet 4096, vikttak 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), missrate 23,39%
  - LRU: 11,84 ns/op (84,44 Mops/s), missrate 26,88%
  - Tidsförhållande: 1,00×, missrate minskad med 3,49 procentenheter
- Kapacitet 16384, vikttak 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), missrate 24,42%
  - LRU: 12,36 ns/op (80,90 Mops/s), missrate 25,40%
  - Snabbare: 1,06×, missrate minskad med 0,98 procentenheter

## Egenskaper

- Upprechter strikt de dubbla invarianterna `len() <= max_entry()` och `weight() <= max_weight()`
- Konstruktion avvisar nollgränser och antalsgränser som överskrider `u32::MAX`; skrivning eller uppdatering avvisar vikter som överskrider `max_weight`, och vid misslyckande ändras inte det befintliga cache-tillståndet
- Väg vid träff: noll länkad-list-omstrukturering, noll extra heap-alloceringar; stödjer uppslagning med lånade nycklar
- Tillhandahåller callback-skrivgränssnittet `insert_on_evict` som undviker `Vec`-allokeringar på högfrekventa evikteringsvägar
- Stödjer poster med nollvikt, fortfarande begränsade av antalsgränsen
- Minne återanvänds via en länklad lista av fria slots; `shrink_to_fit` kan återvinna tomma slots i svansen och komprimera indexet
- Rent safe-Rust-implementation, noll `unsafe`

## Användningsexempel

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Markerar page:1 som besökt, så att den får en andra chans vid evikteringskanning
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // När page:4 sätts in överskrider den totala vikten övre gränsen (1200 > 1024), och den obesökta page:2 ersätts.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Skrivningar som överskrider viktogränsen förkastas utan att ändra befintliga poster.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Gränssnittsbeskrevning

- `WSieve`: Cakens huvudkomponent
  - Konstruktion och tillstånd: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Upphämtning: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Skrivning och borttagning: `insert`、`insert_on_evict`、`remove`、`evict_one`、`trim_to_weight`、`trim_to_len`、`clear`、`shrink_to_fit`
- `InsertOut`: returnvärdet för `insert`, innehåller `replaced` och `evicted_li`
- `Iter`: en iterator som itererar boende poster från nyaste till äldsta utan att modifiera åtkomstmarkörerna
- `Error`: uppräkningslista för fel (`ZeroLimit`、`WeightExceedsMax`、`WeightOverflow`、`CapacityOverflow`), implementerar `Display` och `core::error::Error`
