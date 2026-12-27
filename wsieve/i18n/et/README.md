# wsieve

SIEVE väljastusalgoritmi (NSDI 2024) alusel ehitatud kompaktne topeltpiiranguline (elementide arv ja kogukaal) vahemälu, toetab `no_std` ja `alloc`.

Sisemiselt kasutatakse üht pesade massiivi, kuhu salvestatakse võtmed, väärtused, kaalud, juurdepääsumärgid ja järjekordese nimekirja lingid, lisaks [hashbrown](https://crates.io/crates/hashbrown) `HashTable<u32>` ja [ihash](https://crates.io/crates/ihash) `IHasher` indekseerivad pesad. Iga võti salvestatakse ainult üks kord; lugemispuudutus seab üksnes `visited` bitti, ilma nimekirja sõlme liigutamata; väljastamiskursor `hand` skaneerib kõige vanemast otsast kõige uuema poole, andes külastatud elementidele teise võimaluse.

## Jõudluse hindamine

Hindamiskeskkonnaks on Apple M2 Max, kasutatakse `bench` profiili (optimeeritud täieliku linkimise korral). Võrdlus viidi läbi sama aluse hašitabeliga kahepoolse nimekirjaga LRU vastu Zipfi jaotuse korral (võtmeruum kaheksa korda mahtu suurem, operatsioone kakssada tuhat).

- Maht 4096, kaalu ülempiir 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), tabamatajaka 23,39%
  - LRU: 11,84 ns/op (84,44 Mops/s), tabamatajaka 26,88%
  - Kestvuse suhe: 1,00×, tabamatajaka vähenemine 3,49 protsendipunkti
- Maht 16384, kaalu ülempiir 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), tabamatajaka 24,42%
  - LRU: 12,36 ns/op (80,90 Mops/s), tabamatajaka 25,40%
  - Kiirendus: 1,06×, tabamatajaka vähenemine 0,98 protsendipunkti

## Omadused

- Säilitab rangelt kaks invariantsust: `len() <= max_entry()` ja `weight() <= max_weight()`
- Konstruktor keeldub nullpiirangutest ja elementide ülempiirist, mis ületab `u32::MAX`; kirjutamine või uuendamine keeldub kaalust, mis ületab `max_weight`-i, ning ebaõnnestumisel ei muudeta olemasolevat vahemälu seisundit
- Tabamuse korral nimekirja ümberkorraldamist ei toimu, täiendavaid heap-eraldusi ei eraldata; toetatakse laenatud võtmega päringuid
- Pakub tagasisidega kirjutusliidest `insert_on_evict`, vältides `Vec`-i eraldamist sagedase väljastamise rajal
- Toetab nullkaaluga elemente, millele kehtib endiselt elementide arvu ülempiir
- Mälu taaskasutatakse vabade pesade nimekirja kaudu; `shrink_to_fit` vabastab tagumised tühjad pesad ja tihendab indeksi
- Puhtalt turvaline Rusti rakendus, ilma `unsafe` kasutamiseta

## Kasutusnäide

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Märkib page:1 külastatuks; väljastamisskaneerimisel säilitatakse sellele teine võimalus.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Pärast page:4 sisestamist ületab kogukaal ülempiiri (1200 > 1024), mistõttu väljastatakse külastamata page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Kaalu ülempiiri ületav kirjutamine lükatakse tagasi ega muuda olemasolevaid elemente.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Liidese kirjeldus

- `WSieve`: vahemälu põhiosa
  - Konstruktorid ja olek: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Päringud: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Kirjutamine ja kustutamine: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: `insert` tagastatav tulemus, sisaldab `replaced` ja `evicted_li`
- `Iter`: iteraator, mis käib läbi püsivad elemendid uuest vanema suunas, ilma juurdepääsumärke muutmata
- `Error`: veaenumeratsioon (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), rakendab `Display` ja `core::error::Error`
