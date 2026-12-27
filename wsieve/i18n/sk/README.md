# wsieve

Kompaktná knihovna vyrovnávacej pamäte s dvojitým limitom (počet položiek a celková váha) založená na algoritme SIEVE na vyhodnutie (NSDI 2024), podporujúca `no_std` aj `alloc`.

Interné ukladanie využíva jedno polie slotov na uchovávanie kľúčov, hodnôt, váh, značiek prístupu a odkazov v poradí, pričom indexovanie slotov využíva `HashTable<u32>` z [hashbrown](https://crates.io/crates/hashbrown) a `IHasher` z [ihash](https://crates.io/crates/ihash). Každý kľúč sa ukladá iba raz; pri zásahu sa nastaví iba bit `visited` a uzol reťazca sa nepresúva. Vyhodovací ukazovateľ `hand` skenuje od najstaršej po najnovšiu položku a poskytuje už navštíveným položkám druhú šancu.

## Hodnotenie výkonu

Testovacie prostredie je Apple M2 Max s profilom `bench` (optimalizácia pri úplnom sprevazaní). Porovnanie s obojsmerným reťazcom LRU na rovnakej hashovacej tabuľke prebieha pri Zipfovom rozdelení (kľúčový priestor je osemnásobok kapacity, počet operácií dvesto tisíc).

- Kapacita 4096, horná hranica váhy 16 384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), miera nezásahov 23,39 %
  - LRU: 11,84 ns/op (84,44 Mops/s), miera nezásahov 26,88 %
  - Pomer času: 1,00-násobok, miera nezásahov nižšia o 3,49 percentuálneho bodu
- Kapacita 16 384, horná hranica váhy 65 536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), miera nezásahov 24,42 %
  - LRU: 12,36 ns/op (80,90 Mops/s), miera nezásahov 25,40 %
  - Zrýchlenie: 1,06-násobok, miera nezásahov nižšia o 0,98 percentuálneho bodu

## Funkcie

- Prísne udržiava dve invarianty: `len() <= max_entry()` a `weight() <= max_weight()`
- Konštrukcia odmieta nulové limity aj limit položiek presahujúci `u32::MAX`; zápis alebo aktualizácia odmieta váhu presahujúcu `max_weight` a v prípade zlyhania nemení existujúci stav vyrovnávacej pamäte
- Cesta zásahu nevykonáva žiadne preskupovanie reťazca ani žiadnu ďalšiu alokáciu na halde; podporuje dopyty s požičaným kľúčom
- Poskytuje rozhranie na zapisovanie pomocou spätneho volania `insert_on_evict`, ktoré pri frekventovanom vyhodňovaní umožňuje vyhnúť sa alokácii `Vec`
- Podporuje položky s nulovou váhou, ktoré sú však stále podrobené limitu počtu položiek
- Využíva reťazec voľných slotov na opätovné použitie pamäte; `shrink_to_fit` uvoľní prázdne sloty na konci a skomprimuje index
- Čisto bezpečná implementácia v Ruste, bez použitia `unsafe`

## Ukážka použitia

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Označte page:1 ako navštívenú, aby pri skenovaní na vyhodnutie dostala druhú šancu.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Po vložení page:4 celková váha prekročí hornú hranicu (1200 > 1024), preto sa vyhodí nenavštívená page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Zápis s váhou presahujúcou hornú hranicu sa odmietne a existujúce položky sa nezmenia.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Popis rozhraní

- `WSieve`: hlavná časť vyrovnávacej pamäte
  - Konštrukcia a stav: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Dopyty: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Zapisovanie a odstraňovanie: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: vrátený výsledok operácie `insert`, obsahujúci `replaced` a `evicted_li`
- `Iter`: iterátor prechádzajúci rezидентnými položkami v poradí od najnovšej po najstaršiu, bez zmeny značiek prístupu
- `Error`: výčet chýb (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementujúci `Display` a `core::error::Error`
