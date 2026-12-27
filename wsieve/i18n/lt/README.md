# wsieve

Kompaktiška dvigubo apribojimo (elementų skaičiaus ir bendro svorio) talpyklos biblioteka, pagrįsta SIEVE pašalinimo algoritmu (NSDI 2024), palaikanti `no_std` ir `alloc`.

Viduje naudojamas vienas lizdų masyvas, kuriame saugomi raktai, vertės, svoriai, prieigos žymos ir eilės nuorodos; kartu su [hashbrown](https://crates.io/crates/hashbrown) `HashTable<u32>` ir [ihash](https://crates.io/crates/ihash) `IHasher` indeksavimo lizdais. Kiekvienas raktas saugomas tik vieną kartą: radus jį talpykloje, tik nustatomas `visited` bitas, o grandinės mazgas neperkeliamas. Pašalinimo žymuo `hand` skenuoja nuo seniausio galo link naujausio, suteikdamas jau pasiektiems elementams antrą galimybę.

## Našumo vertinimas

Vertinimo aplinka – Apple M2 Max, naudojamas `bench` konfigūracijos failas (visiško susiejimo atveju įjungiamos optimizacijos). Zipf pasiskirstymo sąlygomis (raktų erdvė aštuonis kartus didesnė už talpyklos talpą, atliekama 200 tūkst. operacijų) rezultatai lyginami su tuo pačiu pagrindu veikiančia dvikryptės grandinės LRU sistema.

- Talpa 4096, svorio viršutinė riba 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), praleidimo rodiklis 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), praleidimo rodiklis 26.88%
  - Laiko santykis: 1.00 karto, praleidimo rodiklis sumažėjo 3.49 procentinio punkto
- Talpa 16384, svorio viršutinė riba 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), praleidimo rodiklis 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), praleidimo rodiklis 25.40%
  - Spartinimo koeficientas: 1.06 karto, praleidimo rodiklis sumažėjo 0.98 procentinio punkto

## Savybės

- Griežtai laikomasi dviejų nekintamųjų sąlygų: `len() <= max_entry()` ir `weight() <= max_weight()`
- Kūrimo metu atmetami nuliniai apribojimai ir elementų skaičiaus viršijimas iki `u32::MAX`; įrašant arba atnaujinant atmetami svoriai, viršijantys `max_weight`, o klaidos atveju ankstesnė talpyklos būsena nepakeičiama
- Radimo atveju grandinė nepermušiama ir neatliekami jokie papildomi krūvos paskirstymai; palaikomi pasiskolintų raktų užklausimai
- Teikiamas grąžinimo skambučio įrašymo sąsajos metodas `insert_on_evict`, leidžiantis dažnų pašalinimų kelyje išvengti `Vec` paskirstymo
- Palaikomi nulinio svorio elementai, tačiau jiems vis tiek taikomas elementų skaičiaus apribojimas
- Atmintis pernaudojama naudojant laisvų lizdų grandinę; `shrink_to_fit` gali atgauti galinius tuščius lizdus ir sutraukti indeksą
- Grynai saugus Rust implementavimas, be nė vieno `unsafe`

## Naudojimo pavyzdys

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Pažymime, kad page:1 jau pasiektas, todėl pašalinimo skenavimo metu jam bus suteikta antroji galimybė.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Įrašius page:4 bendras svoris viršija viršutinę ribą (1200 > 1024), todėl pašalinamas nepasiektas page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Įrašymas, viršijantis svorio viršutinę ribą, atmetamas, o esamų elementų būsena nepakeičiama.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Sąsajos aprašymas

- `WSieve`: pagrindinė talpykla
  - Kūrimas ir būsena: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Užklausos: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Įrašymas ir šalinimas: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: `insert` grąžinamas rezultatas, apimantis `replaced` ir `evicted_li`
- `Iter`: iteratorius, einantis po talpykloje išlikusius elementus nuo naujausio prie seniausio, nepakeičiant prieigos žymų
- `Error`: klaidų enumas (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementuojantis `Display` ir `core::error::Error`
