# wsieve

Et kompakt cache-bibliotek med dobbeltgrænser (antal poster og samlet vægt) baseret på SIEVE-eviktionsalgoritmen (NSDI 2024), med støtte til `no_std` og `alloc`.

Internt bruges et enkelt slot-array til at opbevare nøgler, værdier, vægte, visitmarkører og kø-lænker, i kombination med [hashbrown](https://crates.io/crates/hashbrown) `HashTable<u32>` og [ihash](https://crates.io/crates/ihash) `IHasher` til at indeksere slotte. Hver nøgle opbevares kun én gang; et læse-hit sætter kun `visited`-flaget uden at flytte lænkeliste-noder; eviktionsmarkøren `hand` scanner fra ældst til nyest og giver besøgte poster en anden chance.

## Ydelsestest

Testmiljøet er Apple M2 Max med `bench`-profilen (optimeret ved fuld linkning). Under en Zipf-fordeling (nøgleplads på otte gange kapaciteten, 200.000 operationer) sammenlignes med dobbeltlænkeliste LRU på samme underliggende hashtabel.

- Kapacitet 4096, vægtgrænse 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), miss-rate 23,39%
  - LRU: 11,84 ns/op (84,44 Mops/s), miss-rate 26,88%
  - Tidshandlingsforhold: 1,00 x, miss-rate nedsat med 3,49 procentpoint
- Kapacitet 16384, vægtgrænse 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), miss-rate 24,42%
  - LRU: 12,36 ns/op (80,90 Mops/s), miss-rate 25,40%
  - Hastighedsforøgelse: 1,06 x, miss-rate nedsat med 0,98 procentpoint

## Egenskaber

- Opretholder strengt den dobbelte invariant `len() <= max_entry()` og `weight() <= max_weight()`
- Konstruktion afviser nulgrænser og postergrænser ud over `u32::MAX`; skriv eller opdatering afviser vægte, der overstiger `max_weight`, og ændrer ikke eksisterende cache-tilstand ved fejl
- Hit-stien har nul lænkeliste-omordning, nul ekstra heap-tilordning; understøtter borrow-nøgleforespørgsler
- Tilbyder en callback-skrivegrænseflade `insert_on_evict`, der undgår `Vec`-tilordning på højfrekvente eviktionsveje
- Understøtter poster med nul vægt, som stadig er underlagt postergrænsen
- Genbruger hukommelse via en ledig slot-lænkeliste; `shrink_to_fit` kan frigive tomme endsslot og komprimere indeks
- Ren safe Rust-implementation, nul `unsafe`

## Brugsdemonstration

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Marker page:1 som besøgt, så eviktionsscan giver den en anden chance.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Indsættelse af page:4 medfører, at den samlede vægt overskrider grænsen (1200 > 1024); ubesøgte page:2 evicteres.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Skrivning, der overskrider vægtgrænsen, afvises og ændrer ikke eksisterende poster.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Grænsefladeforvaltning

- `WSieve`: cache-subjektet
  - Konstruktion og tilstand: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Forespørgsler: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Skrivning og sletning: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: returnværdien fra `insert`, indeholder `replaced` og `evicted_li`
- `Iter`: iteratør, der traverserer boende poster fra ny til gammel, uden at ændre visitmarkører
- `Error`: fejl-enum (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementerer `Display` og `core::error::Error`
