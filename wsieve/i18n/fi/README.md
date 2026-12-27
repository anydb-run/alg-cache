# wsieve

Kompakti, kaksoisrajoituksella (oliot ja kokonaispaino) varustettu SIEVE-poisvientialgoritmiin (NSDI 2024) perustuva cachekirjasto. Tukee `no_std`- ja `alloc`-ympäristöjä.

Käyttää sisäisesti yhtä slotitaulukkoa avain-, arvo-, paino-, käynyt- ja ketjumerkintöjen säilyttämiseen; slotit indexoidaan [hashbrown](https://crates.io/crates/hashbrown) -kirjaston `HashTable<u32>`:n ja [ihash](https://crates.io/crates/ihash) -kirjaston `IHasher`:n avulla. Jokainen avain säilytetään vain kerran; osumissa asetetaan ainoastaan `visited`-lippu, eikä ketjusolmuja siirretä. Poisvientikursori `hand` skannaa vanhimman päähä uusimpaan antaen käsitellyille oleille toisen mahdollisuuden.

## Suorituskykytestit

Testiympäristönä on Apple M2 Max. Käytetään `bench`-konfiguraatiota (optimoitu koko linkkauksen kanssa). Vertailu kohdennetaan kaksisuuntaiseen LRU-listaan, joka perustuu samaan hash-tauluun, Zipf-jakauman alaisuudessa (avainavaruus 8 × kapasiteetti, 200 000 operaatiota).

- Kapasiteetti 4096, painon yläraja 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), osumattomuusaste 23,39 %
  - LRU: 11,84 ns/op (84,44 Mops/s), osumattomuusaste 26,88 %
  - Kestossuhde: 1,00-kertainen, osumattomuusaste laskenut 3,49 prosenttiyksikköä
- Kapasiteetti 16384, painon yläraja 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), osumattomuusaste 24,42 %
  - LRU: 12,36 ns/op (80,90 Mops/s), osumattomuusaste 25,40 %
  - Kiihdytys: 1,06-kertainen, osumattomuusaste laskenut 0,98 prosenttiyksikköä

## Ominaisuudet

- Vartaa tiukasti kaksi invarianttia: `len() <= max_entry()` ja `weight() <= max_weight()`
- Rakenteen luonti hylkää nollarajoitukset ja `u32::MAX`:ta ylittävät oliorajoitukset. Kirjoitus tai päivitys hylkää `max_weight`-arvon ylittävän painon, ja epäonnistumisen yhteydessä ei muuteta olemassa olevaa cachetilaa.
- Osumapolkue ei tee ketjun uudelleenjärjestelyjä eikä lisämuistiallokaatioita; tukee lainattuja avaimia kyselyissä
- Tarjoaa kutsutavan kirjoitusliittymän `insert_on_evict`, joka välttää `Vec`-allokaation tiheässä poisvientipolkue
- Tukee nollapainoisten olioiden käyttöä; oliorajoitus sovelletta silti
- Vapaana olevat slotit kiertoon ketjutettuna; `shrink_to_fit` voi palauttaa lopputyhjät slotit ja tiivistää indeksin
- Kokonen turvallinen Rust-toteutus, ei yhtään `unsafe`-paloa

## Käyttöesimerkki

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Merkitse page:1 käsitellyksi, jotta poisvientiskannauksessa sille jätetään toinen mahdollisuus.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // page:4 lisättyä kokonaispaino ylittää ylärajan (1200 > 1024); poisvientikohteeksi valitaan käsittelemätön page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Ylärajaa ylittävä kirjoitus hylätään, eikä olemassa olevia oleita muuteta.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Rajapinnon kuvaus

- `WSieve`: cache-rakenne
  - Rakentaminen ja tila: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Kyselyt: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Kirjoitus ja poisto: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: `insert`-kutsun paluuarvo, joka sisältää kentät `replaced` ja `evicted_li`
- `Iter`: iteraattori, joka käy läpi cacheessa olevat oliot uusimmasta vanhimpaan; ei muuta käynyt-merkkejä
- `Error`: virheetyyppien enum (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementoi `Display` ja `core::error::Error`
