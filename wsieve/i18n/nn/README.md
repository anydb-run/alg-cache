# wsieve

Eit kompakt cache-bibliotek med to grenser (posttal og total vekt) basert på SIEVE-soteringsalgoritmen (NSDI 2024), med støtte for `no_std` og `alloc`.

Internt brukar ein eitt enkelt slot-array for å lagra nøkkeler, verdiar, vekter, tilgangsmarkeringar og kølänkar, i kombinasjon med `HashTable<u32>` frå [hashbrown](https://crates.io/crates/hashbrown) og `IHasher` frå [ihash](https://crates.io/crates/ihash) for å indeksere plassane. Kvart nøkkel blir berre lagra ein gong; ved treff vert berre `visited`-flagget sett utan å flytte køknutar. Soteringspeikaren `hand` skannar frå eldst mot nyast og gjev besøkta poster eiandre sjanse.

## Ytingstest

Testmiljøet er Apple M2 Max, med `bench`-profil (optimalisert ved full länking), og samanliknar mot toveiskande lenklist-LRU med same underliggjande hashtabell under Zipf-fordeling (nøkkelrom á otte gonger kapasiteten, to hundre tusen operasjonar).

- Kapasitet 4096, vektgrense 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), mislukkingsprosent 23,39 %
  - LRU: 11,84 ns/op (84,44 Mops/s), mislukkingsprosent 26,88 %
  - Tidsforhold: 1,00 gonger, mislukkingsprosenten ned med 3,49 prosentpoeng
- Kapasitet 16384, vektgrense 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), mislukkingsprosent 24,42 %
  - LRU: 12,36 ns/op (80,90 Mops/s), mislukkingsprosent 25,40 %
  - Forskringsfaktor: 1,06 gonger, mislukkingsprosenten ned med 0,98 prosentpoeng

## Eigenskapar

- Vedheld strengt `len() <= max_entry()` og `weight() <= max_weight()` som doble invariantar
- Konstruksjon avvís nullgrenser og postgrenser over `u32::MAX`; skriving eller oppdatering avvís vekter over `max_weight`, og ved feil endrar ikkje eksisterande cache-tilstand
- Treffstien har null køomordning og null ekstra høgmemoridistribusjon; støttar spel med nøkkelsreferansar
- Tilbyr kallsbakre skrivegrenseflate `insert_on_evict` som unngår `Vec`-distribusjon på høgfrekvens soteringssti
- Støttar nullvekt-poster, framleis underlagt postgrensa
- Rebrukar minne gjennom ei inaktiv plassenivå-lenkliste; `shrink_to_fit` kan gjenvinne tomme sluttplacear og komprimere indeksen
- Rent trygg Rust-implementasjon, null `unsafe`

## Brukstilbode

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Marker page:1 som besøkt; ved soterings-skanning får den eiandre sjanse.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Etter innsetting av page:4 overskrid total vekt grensa (1200 > 1024); soterer ubesøkt page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Skriving som overskrider vektgrensa vert avvist og endrar ikkje eksisterande poster.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Grenseflateskildring

- `WSieve`: cache-objektet
  - Konstruksjon og tilstand: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Spel: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Skriving og sletting: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: returlauget frå `insert`, inneheld `replaced` og `evicted_li`
- `Iter`: iteratør som går gjennom plasserte poster frå nyast til eldste utan å endre tilgangsmarkeringar
- `Error`: feil-tally (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementerer `Display` og `core::error::Error`
