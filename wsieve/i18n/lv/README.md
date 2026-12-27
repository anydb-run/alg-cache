# wsieve

Kompakts kešatmiņas modulis ar diviem ierobežojumiem (ierakstu skaits un kopējais svars), kas balstīts uz SIEVE izmešanas algoritmu (NSDI 2024), un atbalsta `no_std` un `alloc`.

Iekšēji tiek izmantots viens slota masīvs, kurā tiek glabātas atslēgas, vērtības, svari, piekļuves atzīmes un saites rindā. Tas darbojas kopā ar [hashbrown](https://crates.io/crates/hashbrown) moduļa `HashTable<u32>` un [ihash](https://crates.io/crates/ihash) moduļa `IHasher` indeksēšanas slotiem. Katra atslēga tiek glabāta tikai vienu reizi; lasīšanas trāpījums tikai iestatī `visited` bitu un nepārvieto saraksta mezglu; izmešanas kursors `hand` skenē no vecākās puses uz jaunāko, sniedzot apmeklētajiem ierakstiem otru iespēju.

## Veiktspējas novērtējums

Novērtējums veikts Apple M2 Max vidē, izmantojot `bench` konfigurācijas failu (optimizācija, kad iespējota pilna saite). Zipf sadalījuma apstākļos (atslēgu telpa ir astoņas reizes lielāka par ietilpību un ir 200 000 operāciju) tika salīdzināta divvirzienu saraksta LRU ar tādu pašu apakšējo hashtabulu.

- Ietilpība 4096, svara ierobežojums 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), netrāpījumu rādītājs 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), netrāpījumu rādītājs 26.88%
  - Laika attiecība: 1.00 reizes, netrāpījumu rādītājs samazinājies par 3.49 procentpunktiem
- Ietilpība 16384, svara ierobežojums 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), netrāpījumu rādītājs 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), netrāpījumu rādītājs 25.40%
  - Paātrinājuma koeficients: 1.06 reizes, netrāpījumu rādītājs samazinājies par 0.98 procentpunktiem

## Iespējas

- Stingri tiek uzturēti divi nemainīgie nosacījumi: `len() <= max_entry()` un `weight() <= max_weight()`
- Konstruēšana noraida nulles ierobežojumus un ierakstu skaita ierobežojumus, kas pārsniedz `u32::MAX`; rakstīšana vai atjaunināšana noraida svarus, kas pārsniedz `max_weight`, un neveiksmes gadījumā esošais kešatmiņas stāvoklis netiek mainīts
- Trāpījuma ceļā nav saraksta pārkārtošanas un nav papildu kaudes allokāciju; atbalstīta atslēgu meklēšana, aizņemot atsauci
- Tiek nodrošināta atgriezeniskās saites rakstīšanas saskarne `insert_on_evict`, kas biežas izmešanas ceļā ļauj izvairīties no `Vec` allokācijas
- Atbalsta ierakstus ar nulli svaru, taču tos joprojām ierobežo ierakstu skaits
- Atmiņa tiek atkārtoti izmantota, izmantojot brīvo slotu sarakstu; `shrink_to_fit` var atgūt tukšos slotus beigās un saspiest indeksu
- Tīra, droša Rust implementācija bez `unsafe`

## Lietošanas piemērs

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Atzīmē page:1 kā apmeklētu, lai izmešanas skenēšanas laikā tam tiktu saglabāta otrā iespēja.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Pēc page:4 ievietošanas kopējais svars pārsniedz ierobežojumu (1200 > 1024), tāpēc tiek izmests neapmeklētais page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Rakstīšana, kas pārsniedz svara ierobežojumu, tiek noraidīta un nemainā esošos ierakstus.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Saskarnes apraksts

- `WSieve`: kešatmiņas galvenā struktūra
  - Konstruēšana un stāvoklis: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Meklēšana: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Rakstīšana un dzēšana: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: `insert` atgriešanas rezultāts, kas ietver `replaced` un `evicted_li`
- `Iter`: iterators, kas pārlūko atlikušos ierakstus no jaunākā uz vecāko, nemainot piekļuves atzīmes
- `Error`: kļūdu uzskaitījums (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), kas īsteno `Display` un `core::error::Error`
