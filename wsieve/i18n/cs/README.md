# wsieve

Kompaktní cache knihovna s dvojitou limitací (počet položek a celková váha) na základě algoritmu SIEVE (NSDI 2024), podporuje `no_std` i `alloc`.

Interně používá jediné pole slotů pro klíče, hodnoty, váhy, přístupové značky a odkazy do fronty; sloty indexuje `HashTable<u32>` z [hashbrown](https://crates.io/crates/hashbrown) a `IHasher` z [ihash](https://crates.io/crates/ihash). Každý klíč je uložen pouze jednou; při trefě při čtení se pouze nastaví `visited` a uzly řetězce se neposouvají; kurzor evikce `hand` skenuje od nejstaršího po nejnovější konec a poskytuje navštíveným položkám druhou šanci.

## Výkonnostní testy

Testovací prostředí: Apple M2 Max, konfigurace `bench` (optimalizováno pro plné propojování); srovnání s obousměrně očkovaným seznamem LRU na stejné základní hash tabulce při Zipfově distribuci (prostor klíčů 8× kapacita, 200 000 operací).

- Kapacita 4096, horní limit váhy 16384:
  - `wsieve`: 1
  - LRU: 11,84 ns/op (84,44 Mops/s), neúspěšná míra 26,88 %
  - Poměr doby: 1,00násobek, neúspěšná míra snížena o 3,49 p. b.
- Kapacita 16 384, horní limit váhy 65 536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), neúspěšná míra 24,42 %
  - LRU: 12,36 ns/op (80,90 Mops/s), neúspěšná míra 25,40 %
  - Zrychlení: 1,06násobek, neúspěšná míra snížena o 0,98 p. b.

## Vlastnosti

- Přísně udržuje dvojí invariant: `len() <= max_entry()` a `weight() <= max_weight()`
- Konstruktor odmítá nulové limity i horní limit počtu záznamů přesahující `u32::MAX`; zápis nebo aktualizace odmítá váhu přesahující `max_weight` a při selhání nemění stávající stav cache
- Cesta při trefě: nulové přeskupování řetězce, nulové další alokace v kmeni; podpora dotazu s vypůjčeným klíčem
- Callbackové zápisové rozhraní `insert_on_evict`, které na cestě s vysokou frekvencí vyřazování vyhne alokaci `Vec`
- Podporuje záznamy s nulovou vahou, stále omezené horním limitem počtu záznamů
- Přezvedkování paměti pomocí řetězce volných slotů; `shrink_to_fit` uvolní prázdné sloty na konci a stlačí index
- Čistě bezpečná implementace v Rustu, nula `unsafe`

## Ukázka použití

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Označí page:1 jako navštívenou, při skenování vyřazování jí zůstává druhá šance.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Po vložení page:4 celková váha přesáhne limit (1200 > 1024), vyřadí nenavštívenou page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Zápis přesahující horní limit váhy bude odmítnut a stávající záznamy zůstanou nezměněny.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Rozhraní

- `WSieve`: hlavní tělo cache
  - Konstrukce a stav: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Dotaz: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Zápis a odstraňování: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: výsledek vrácený z `insert`, obsahuje `replaced` a `evicted_li`
- `Iter`: iterátor procházející rezidentní záznamy od nejnovějšího k nejstaršímu, nemění přístupové značky
- `Error`: enum chyby (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementace `Display` a `core::error::Error`
