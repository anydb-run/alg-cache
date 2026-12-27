# wsieve

Bibliotekë kompakte keshë me dy kufizime (numri i elementeve dhe pesha totale), bazuar në algoritmin e eliminimit SIEVE (NSDI 2024), që mbështet `no_std` dhe `alloc`.

Brenda përdoret një vektor i vetëm slotesh për të ruajtur çelësat, vlerat, peshat, shenjat e aksesimit dhe lidhjet e radhës, bashkë me indeksimin e sloteve përmes `HashTable<u32>` të [hashbrown](https://crates.io/crates/hashbrown) dhe `IHasher` të [ihash](https://crates.io/crates/ihash). Çdo çelës ruhet vetëm një herë; kur ndodh një goditje leximi, thjesht vendoset biti `visited` dhe nyja e listës së lidhur nuk zhvendoset. Treguesi i eliminimit `hand` skanon nga skaji më i vjetër drejt atij më të ri, duke u dhënë elementeve të aksesuar një mundësi të dytë.

## Vlerësimi i performancës

Mjedisi i testimit është Apple M2 Max, duke përdorur skedarin e konfigurimit `bench` (me optimizim kur aktivizohet lidhja e plotë). Nën shpërndarjen Zipf (hapësira e çelësave tetëfish e kapacitetit dhe dyqind mijë operacione), krahasohet me LRU-në me listë të lidhur dydrejtimëshe që përdor të njëjtën tabelë hash themelore.

- Kapacitet 4096, kufi maksimal i peshës 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), normë humbjesh 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), normë humbjesh 26.88%
  - Raporti i kohës: 1.00 herë, normë humbjesh më e ulët me 3.49 pikë përqindjeje
- Kapacitet 16384, kufi maksimal i peshës 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), normë humbjesh 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), normë humbjesh 25.40%
  - Raporti i përshpejtimit: 1.06 herë, normë humbjesh më e ulët me 0.98 pikë përqindjeje

## Karakteristikat

- Ruajnë rreptësisht dy invariante: `len() <= max_entry()` dhe `weight() <= max_weight()`
- Ndërtimi refuzon kufizime zero dhe kufi elementesh që e tepron `u32::MAX`; shkrimet ose përditësimet me peshë që e tepron `max_weight` refuzohen dhe, në rast dështimi, nuk ndryshojnë gjendjen ekzistuese të keshës
- Rruga e goditjes nuk bën asnjë rirregullim të listës së lidhur dhe as ndonjë alokim shtesë në grumbull; mbështet kërkesat me çelës të huazuar
- Ofron ndërfaqen e shkrimit me kthim `insert_on_evict`, që shmang alokimin e `Vec`-ut në rrugën e eliminimeve të shpeshta
- Mbështet elemente me peshë zero, të cilat prapë i nënshtrohen kufirit të numrit të elementeve
- Përdor nga e mira listën e lidhur të sloteve të lira për të ripërdorur memorien; `shrink_to_fit` mund të çmontojë slotet e lira në fund dhe të kompresojë indeksin
- Implementim Rust plotësisht i sigurt, pa asnjë `unsafe`

## Shembull përdorimi

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Shenjoni page:1 si të aksesuar, që skanimi i eliminimit t'i ruajë një mundësi të dytë.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Pas futjes së page:4, pesha totale e tepron kufirin (1200 > 1024), ndaj eliminohet page:2, i cili nuk është aksesuar.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Shkrimet që tepron kufirin e peshës refuzohen dhe nuk ndryshojnë elementet ekzistuese.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Shpjegimi i ndërfaqes

- `WSieve`: trupi kryesor i keshës
  - Ndërtimi dhe gjendja: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Kërkesat: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Shkrimet dhe fshirjet: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: rezultati i `insert`, që përfshin `replaced` dhe `evicted_li`
- `Iter`: iteruesi që kalon mbi elementet e rezidente në rend nga më i riu te më i vjetri, pa ndryshuar shenjat e aksesimit
- `Error`: enumerimi i gabimeve (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), që implementon `Display` dhe `core::error::Error`
