# wsieve

Kompakt cache-bibliotek med dobbel grense (antall elementer og total vekt) basert på SIEVE-evikteringsalgoritmen (NSDI 2024), støtter `no_std` og `alloc`.

Internt brukes en enkelt slottmasse for nøkler, verdier, vekter, aksessflagg og koppelistepeker, i kombinasjon med `HashTable<u32>` fra [hashbrown](https://crates.io/crates/hashbrown) og `IHasher` fra [ihash](https://crates.io/crates/ihash) som indeksert slott. Hver nøkkel lagres kun én gang; ved treff settes bare `visited`, uten å flytte lenkeliste-noder. Evikteringsviseren `hand` skanner fra eldste til nyeste og gir besøkte elementer en andre sjanse.

## Ytelsesmåling

Testmiljøet er Apple M2 Max med `bench`-profil (optimalisert for full kobling), sammenlignet mot en todobbeltkoblet LRU-lenkeliste med samme underliggende hasjtabell, ved Zipf-fordeling (nøkkelrom på åtte ganger kapasitet, to hundre tusen operasjoner).

- Kapasitet 4096, vektgrense 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), bomrate 23,39 %
  - LRU: 11,84 ns/op (84,44 Mops/s), bomrate 26,88 %
  - Tid-forhold: 1,00 ganger, bomrate redusert med 3,49 prosentpoeng
- Kapasitet 16384, vektgrense 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), bomrate 24,42 %
  - LRU: 12,36 ns/op (80,90 Mops/s), bomrate 25,40 %
  - Hastighetsforhold: 1,06 ganger, bomrate redusert med 0,98 prosentpoeng

## Egenskaper

- Opprettholder strengt doble invariante: `len() <= max_entry()` og `weight() <= max_weight()`
- Konstruksjon avviser nullgrenser og elementgrenser over `u32::MAX`; skriving eller oppdatering avviser vekter over `max_weight`, og ved feil endres ikke eksisterende cache-tilstand
- Treffsbane: ingen lenkeliste-omlegging, ingen ekstra heap-allokeringer; støtter lånt nøkkelssøk
- Tilbys callback-skrivegrensesnitt `insert_on_evict` som unngår å allokere `Vec` på hyppige evikteringsbaner
- Støtter nullvekts-elementer, fortsatt underlagt elementgrensen
- Gjenbruker minne via en lenkeliste over tomme slott; `shrink_to_fit` kan gjenvinne tomme slott i enden og komprimere indeksen
- Helt sikker Rust-implementasjon, null `unsafe`

## Bruksdemonstrasjon

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Marker page:1 som besøkt, slik at evikteringsscanen reserverer en andre sjanse for den.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Etter at page:4 er innføyd, overstiger totalvekten grensen (1200 > 1024), og ubesøkt page:2 evikteres.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Skriving som overskrider vektgrensen avvises, og eksisterende elementer endres ikke.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Grensesnittbeskrivelse

- `WSieve`: cache-hovedkroppen
  - Konstruksjon og tilstand: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Søk: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Skriving og sletting: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: returverdi fra `insert`, inneholder `replaced` og `evicted_li`
- `Iter`: iteratør som går gjennom aktive elementer fra nyeste til eldste, endrer ikke aksessflagg
- `Error`: feil-enum (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementerer `Display` og `core::error::Error`
