# wsieve

Kompakta duoblimita (nombro de eniroj kaj totala pezo) kaŝmemora biblioteko bazita sur la SIEVE-elimina algoritmo (NSDI 2024), kun subteno por `no_std` kaj `alloc`.

Interne uzas unu solan slotan aron por stoki ŝlosilojn, valorojn, pezojn, alirmarkojn kaj atendovicajn ligojn, kune kun la `HashTable<u32>` de [hashbrown](https://crates.io/crates/hashbrown) kaj la `IHasher`-indeksaj slotoj de [ihash](https://crates.io/crates/ihash). Ĉiu ŝlosilo estas konservita nur unufoje; ĉe trafita legado nur la `visited`-bito estas metita, sen movi nodon de la ĉeno. La elimina kursoro `hand` skanas de la plej malnova fino al la plej nova, donante duan ŝancon al jam aliritaj eniroj.

## Rendimentaj provoj

La provmedio estas Apple M2 Max, uzante la `bench`-agordon (kun optimumigo por plena ligado), komparante sub Zipf-distribuo (ŝlosilspaco okoble la kapacito, ducent mil operacioj) kun duflanka ĉena LRU sur la sama suba hashtabelo.

- Kapacito 4096, peza limo 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), maltrafa proporcio 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), maltrafa proporcio 26.88%
  - Raportita tempo: 1.00-obla, maltrafa proporcio malpliiĝis je 3.49 procentpunktoj
- Kapacito 16384, peza limo 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), maltrafa proporcio 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), maltrafa proporcio 25.40%
  - Akcelo: 1.06-obla, maltrafa proporcio malpliiĝis je 0.98 procentpunktoj

## Ecoj

- Rigore konservas la du konstantajn kondiĉojn `len() <= max_entry()` kaj `weight() <= max_weight()`
- Konstruado rifuzas nulajn limojn kaj enirajn limojn superantajn `u32::MAX`; skriboj aŭ ĝisdatigoj kun pezo superanta `max_weight` estas rifuzataj, kaj en kazo de malsukceso la ekzistanta kaŝmemora stato ne estas ŝanĝata
- La trafita vojo ne faras nenian ĉenreordigon nek aldonajn stakajn asignojn; subtenas demandojn per pruntitaj ŝlosiloj
- Provizas revenvokan skribinterfacon `insert_on_evict`, kiu evitas asigni `Vec` en ofte eliminataj vojoj
- Subtenas enirojn kun nula pezo, kiuj tamen restas submetitaj al la enira limo
- Reuzas memoron per atendovico de liberaj slotoj; `shrink_to_fit` povas liberigi malplenajn slotojn ĉe la fino kaj kunpremi la indekson
- Plene sekura Rust-implemento, kun nulo `unsafe`

## Ekzemplo de uzo

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Marku page:1 kiel aliritan, por ke ĝi ricevu duan ŝancon dum la elimina skanado.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Post enmeto de page:4, la totala pezo superas la limon (1200 > 1024), do la nealirita page:2 estas eliminita.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Skriboj superantaj la pezan limon estas rifuzataj kaj ne ŝanĝas la ekzistantajn enirojn.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Interfaca priskribo

- `WSieve`: la ĉefa kaŝmemoro
  - Konstruado kaj stato: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Demandoj: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Skriboj kaj forigoj: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: la revena rezulto de `insert`, inkluzivante `replaced` kaj `evicted_li`
- `Iter`: iterilo, kiu trapasas la restantajn enirojn de la plej nova al la plej malnova ordo, sen ŝanĝi alirmarkojn
- `Error`: erara enumo (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), kiu efektivigas `Display` kaj `core::error::Error`
