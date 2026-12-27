# wsieve

'n Kompakte dubbelbeperkings- (entritetaal en gesagte) stoorbank gebaseer op die SIEVE-uitskakelalgoritme (NSDI 2024), met `no_std`- en `alloc`-ondersteuning.

Gebruik intern 'n enkele slot-reeks om sleutels, waardes, gewigte, besoekvlaggetjies en reekskoppels op te bergruim, saam met `HashTable<u32>` van [hashbrown](https://crates.io/crates/hashbrown) en `IHasher` van [ihash](https://crates.io/crates/ihash) om slotte te indeks. Elke sleutel word slegs een keer gestoor; 'n leesklim skakel slegs `visited` en verskuif geen gekoppelde-lys-knoppies nie; die uitskakel-koersor `hand` skandeer van die oudste na die nuutste einde en bied besoekte entrees 'n tweede kans.

## Prestasietoe

Toetse omgewing is Apple M2 Max, met die `bench`-profiel (geoptimeer met volle skakeltydsoptimering), wat 'n dubbels-koppeling LRU met dieselfde onderliggende hashtafel onder 'n Zipf-verdeling (sleutelruimte agt keer die kapasiteit, twintig-duisend operasies) vergelyk.

- Kapasiteit 4096, gewigplafond 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), nietrefpersentasie 23,39%
  - LRU: 11.84 ns/op (84.44 Mops/s), nietrefpersentasie 26,88%
  - Duurverhouding: 1,00×, nietrefpersentasie verminder met 3,49 persentasie-punte
- Kapasiteit 16384, gewigplafond 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), nietrefpersentasie 24,42%
  - LRU: 12.36 ns/op (80.90 Mops/s), nietrefpersentasie 25,40%
  - Versnelling: 1,06×, nietrefpersentasie verminder met 0,98 persentasie-punte

## Kenmerke

- Handhaaf streng die dubbele onwrikbaarhede `len() <= max_entry()` en `weight() <= max_weight()`
- Konstruksie weier nul-beperking en entreeplafond bo `u32::MAX`; skryf- of bywerk-operasies weier gewigte wat `max_weight` oorskry, en op faling word die bestaande stoorbank-toestand nie gewysig nie
- Klim-pad met nul lys-herskikking en nul bykomende stapeltoewysing; ondersteun geleende-sleutel-opvragte
- Bied 'n terugroep-skryfkoppelvlak `insert_on_evict` wat `Vec`-toewysing op die hoë-frekwensie-uitskakelpad vermy
- Onesteun nulgwig-entrites, steeds onderworpe aan die entrieplassperk
- Hergebruik geheue via 'n vrye-slot-gekoppelde lys; `shrink_to_fit` herwin agterste leë slotte en druk die indeks saam
- Heeltemaal veilige Rust- Implementasie, nul `unsafe`

## Gebruiksdemonstrasie

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Merk page:1 as besoek, reserver 'n tweede kans vir hom tydens uitskakel-scan.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Na die invoeg van page:4 oorskry die totale gewig die plafond (1200 > 1024), en die onbesoeke page:2 word uitgeskakel.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Skrywe wat die gewigplafond oorskry word geweier, en bestaande entrites word nie gewysig nie.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Koppelvlakbeskrywing

- `WSieve`: die stoorbankliggaam
  - Konstruksie en toestand: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Opvrag: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Skryf en verwydering: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: die terugkeerresultaat van `insert`, bevat `replaced` en `evicted_li`
- `Iter`: 'n iterator oor verblyf entrites in nuutste-na-oudste volgorde, wysig nie besoekflaggies nie
- `Error`: fout-enumerasie (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementeer `Display` en `core::error::Error`
