# wsieve

Kompaktna knjižnica za keširanje s dvostrukim ograničenjem (broj stavki i ukupna težina) temeljena na SIEVE algoritmu za isključivanje (NSDI 2024), s podrškom za `no_std` i `alloc`.

Interno koristi jedinstveni niz slotova za pohranu ključeva, vrijednosti, težina, oznaka pristupa i pokazivača liste, uz `HashTable<u32>` iz [hashbrown](https://crates.io/crates/hashbrown) i `IHasher` iz [ihash](https://crates.io/crates/ihash) za indeksiranje slotova. Svaki ključ pohranjen je samo jednom; pogotak pri čitanju postavlja samo `visited` bez pomicanja čvorova liste; kursor za isključivanje `hand` skenira od najstarijeg prema najnovijem, dajući drugu priliku pristupljenim stavkama.

## Procjena performansi

Okruženje procjene: Apple M2 Max, koristi se profil `bench` (optimizirano uz potpulo povezivanje), usporedba s LRU na dvostruko usmjerenoj listi s istom tablicom heširanja, pod Zipfovom distribucijom (prostor ključeva 8× kapaciteta, 200 000 operacija).

- Kapacitet 4096, gornja granica težine 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), stopa promašaja 23,39 %
  - LRU: 11,84 ns/op (84,44 Mops/s), stopa promašaja 26,88 %
  - Omjer vremena: 1,00×, stopa promašaja smanjena za 3,49 postotnih boda
- Kapacitet 16384, gornja granica težine 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), stopa promašaja 24,42 %
  - LRU: 12,36 ns/op (80,90 Mops/s), stopa promašaja 25,40 %
  - Ubrzanje: 1,06×, stopa promašaja smanjena za 0,98 postotnih boda

## Značajke

- Strogo se održava dvostruki invariant: `len() <= max_entry()` i `weight() <= max_weight()`
- Konstruktor odbija nultu granicu te broj stavki veći od `u32::MAX`; pisanje ili ažuriranje odbija težinu veću od `max_weight`, a pri neuspjehu ne mijenja postojeće stanje keša
- Putanja pogoćka bez preuređivanja liste i bez dodatnih alocacija na heapu; podržava upit posuđenim ključem
- Pozivačko sučelje za pisanje `insert_on_evict` izbjegava alociranje `Vec` na putanji s visokom učestalošću isključivanja
- Podržane stavke s nul-težinom, i dalje ograničene gornjom granicom broja stavki
- Ponovna upotreba memorije preko liste praznih slotova; `shrink_to_fit` oslobađa prazne slotove na kraju i komprimira indeks
- Potpuno sigurna Rust implementacija, bez `unsafe`

## Primjer korištenja

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1 označi kao posjećen; pri skenu isključivanja zadrži mu drugu priliku.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Nakon umetanja page:4 ukupna težina prelazi granicu (1200 > 1024); isključi neposjećen page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Pisanje koje prelazi gornju granicu težine odbija se i ne mijenja postojeće stavke.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Opis sučelja

- `WSieve`: glavni entitet keša
  - Konstrukcija i stanje: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Upit: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Pisanje i brisanje: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: povratna vrijednost funkcije `insert`, sadrži `replaced` i `evicted_li`
- `Iter`: iterator koji prolazi kroz rezidentne stavke od najnovije prema najstarijoj, ne mijenja oznake pristupa
- `Error`: enum pogrešaka (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementira `Display` i `core::error::Error`
