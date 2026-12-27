# wsieve

A SIEVE evikciós algoritmuson (NSDI 2024) alapuló kompakt, kettős korlátozású (bejegyzésszám és összsúly) gyorsítótár-könyvtár, `no_std` és `alloc` támogatással.

Belsejében egyetlen slot-tömbben tárolja a kulcsokat, értékeket, súlyokat, elérési jelöléseket és a sorösszekötéseket; indexelésre a [hashbrown](https://crates.io/crates/hashbrown) `HashTable<u32>`-jét és az [ihash](https://crates.io/crates/ihash) `IHasher`-ét használja. Minden kulcsot egyetlen példányban tárol; egy találati olvasás csak a `visited` jelet állítja be, nem mozgat listaelemeket. Az evikciós kurzor (`hand`) a legrégebbi végtől a legújabb felé pásztázza a sors, második esélyt adva a már elérésre került bejegyzéseknek.

## Teljesítmény-értékelés

Az értékelési környezet Apple M2 Max, a `bench` konfigurációs profillal (teljes linkelésnél optimalizálva); Zipf-eloszlás mellett (a kulcskészlet a kapacitás nyolcszorosa, 200 000 művelet) azonos alapul-hash táblájú kétszeresen láncolt LRU-val való összehasonlítás.

- Kapacitás: 4096, súlykorlát: 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), nemtalálat-arány 23,39%
  - LRU: 11,84 ns/op (84,44 Mops/s), nemtalálat-arány 26,88%
  - Időarány: 1,00-szeres, a nemtalálat-arány 3,49 százalékponttal csökkent
- Kapacitás: 16384, súlykorlát: 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), nemtalálat-arány 24,42%
  - LRU: 12,36 ns/op (80,90 Mops/s), nemtalálat-arány 25,40%
  - Gyorsítási arány: 1,06-szeres, a nemtalálat-arány 0,98 százalékponttal csökkent

## Funkciók

- Szigorúan fenntartja a `len() <= max_entry()` és a `weight() <= max_weight()` kettős invariánst
- A konstruktó elutasítja a nulla korlátot és a `u32::MAX`-ot meghaladó bejegyzéskorlátot; az írás vagy frissítés elutasítja a `max_weight`-et meghaladó súlyt, és hibás esetben nem módosítja a meglévő gyorsítótár-állapotot
- Találati úton nulla listaelem-átrendezés, nulla további heap-foglalás; kölcsönzött kulcsú lekérdezést támogat
- Visszahívásos írói interfészt biztosít `insert_on_evict` néven, amely a gyakori evikciós úton elkerüli a `Vec` foglalását
- Nulla súlyú bejegyzéseket támogat, a bejegyzéskorlát határon belül marad
- Szabad slotok láncolta révén újrafelhasználja a memóriát; a `shrink_to_fit` visszavonja a végüres slotokat és tömöríti az indexet
- Tiszta, biztonságos Rust implementáció, nulla `unsafe`

## Használati demó

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // A page:1-et látogatottnak jelöljük; az evikciós pásztázás második esélyt ad neki.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // A page:4 beszúrása után az összsúly meghaladja a korlátot (1200 > 1024), így a nem látogatott page:2-t evikuáljuk ki.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // A súlykorlátot meghaladó írás el lesz utasítva, és nem módosítja a meglévő bejegyzéseket.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Interfész leírása

- `WSieve`: a gyorsítótár törzse
  - Konstrukció és állapot: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Lekérdezés: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Írás és törlés: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: az `insert` visszatérési eredménye, amely tartalmazza a `replaced` és az `evicted_li` mezőt
- `Iter`: a rezidens bejegyzéseket új→öreg sorrendben bejáró iterátor, nem módosítja az elérési jelöléseket
- `Error`: hiba-enum (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementálja a `Display`-t és a `core::error::Error`-t
