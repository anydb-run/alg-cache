# wsieve

Een compacte cachebibliotheek met dubbele limieten (aantal items en totaal gewicht), gebaseerd op het SIEVE-evictiealgoritme (NSDI 2024), met ondersteuning voor `no_std` en `alloc`.

Interne opslag in een enkele slotmatrix voor sleutels, waarden, gewichten, visitatiemarkeringen en wachtrijkoppelingen, in combinatie met `HashTable<u32>` van [hashbrown](https://crates.io/crates/hashbrown) en `IHasher` van [ihash](https://crates.io/crates/ihash) voor slotindexering. Elke sleutel wordt slechts één keer opgeslagen; een leestref zet alleen `visited` en verplaatst geen ketennode; de evictiecursor `hand` scant van oudste naar nieuwste en biedt bezochte items een tweede kans.

## Prestatietests

De testomgeving is een Apple M2 Max, met het `bench`-profiel (geoptimaliseerd bij volledige linkering), waarbij onder een Zipf-verdeling (sleutelruimte achtmaal de capaciteit, tweehonderd duizend operaties) wordt vergeleken met een dubbelgekoppeld-lijst LRU op dezelfde onderliggende hashtabel.

- Capaciteit 4096, gewichtslimiet 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), missratio 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), missratio 26.88%
  - Snelheidsverhouding: 1.00×, missratio 3.49 procentpunten lager
- Capaciteit 16384, gewichtslimiet 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), missratio 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), missratio 25.40%
  - Versnelling: 1.06×, missratio 0.98 procentpunten lager

## Functies

- Strikte handhaving van de dubbele invarianten `len() <= max_entry()` en `weight() <= max_weight()`
- Constructie wijst een nul-limiet en een itemslimiet boven `u32::MAX` af; schrijven of bijwerken wijst een gewicht boven `max_weight` af en wijzigt bij een mislukking de bestaande cachestatus niet
- Trefpad zonder ketenherordering en zonder extra heap-toewijzingen; ondersteunt zoeken met geleende sleutels
- Biedt de callback-schrijfmethode `insert_on_evict`, die op de veelvoorkomende evictiepad de toewijzing van een `Vec` voorkomt
- Ondersteunt items met nul gewicht, nog steeds onderhevig aan de itemslimiet
- Geheugenuitwisseling via een vrij-slotslijst; `shrink_to_fit` kan lege slots aan het einde vrijgeven en de index comprimeren
- Puur veilige Rust-implementatie, nul `unsafe`

## Gebruiksdemonstratie

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Markeer page:1 als bezocht; de evictiescan bewaart voor dit item een tweede kans.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Na invoering van page:4 overschrijdt het totaalgewicht de limiet (1200 > 1024); evicteer de ongebezoekte page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Een schrijven dat de gewichtslimiet overschrijdt wordt afgewezen en wijzigt bestaande items niet.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Interfacedocumentatie

- `WSieve`: het cache-lichaam
  - Constructie en status: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Zoeken: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Schrijven en verwijderen: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: het resultaat van `insert`, bevat `replaced` en `evicted_li`
- `Iter`: een iterator die resident items van nieuw naar oud afloopt, wijzigt de visitatiemarkeringen niet
- `Error`: foutenum (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementeert `Display` en `core::error::Error`
