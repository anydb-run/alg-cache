# wsieve

Kompaktna predpomnilniška knjižnica z dvojno omejitvijo (število vnosov in skupna teža), ki temelji na algoritmu izločanja SIEVE (NSDI 2024) in podpira `no_std` ter `alloc`.

V notranjosti uporablja eno samo polje rež, v katerem so shranjeni ključi, vrednosti, teže, oznake dostopa in povezave v vrsti, ter s pomočjo `HashTable<u32>` iz [hashbrown](https://crates.io/crates/hashbrown) in `IHasher` iz [ihash](https://crates.io/crates/ihash) indeksira reže. Vsak ključ je shranjen le enkrat; ob zadetku pri branju se samo nastavi bit `visited`, vozlišča v verigi pa se ne premaknejo. Kazalec izločanja `hand` pregleduje reže od najstarejšega do najnovejšega konca in tako dostopanim vnosom zagotavlja drugo priložnost.

## Meritve zmogljivosti

Meritve so bile izvedene na Apple M2 Max s profilom `bench` (optimizacije ob polni povezavi). Pri Zipfovi porazdelitvi (prostor ključev je osemkratnik zmogljivosti, število operacij dvesto tisoč) je bila primerjava z dvosmerno verigo LRU, ki uporablja enako spodnjo raven hash-table.

- Zmogljivost 4096, zgornja meja teže 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), delež zamujanj 23,39 %
  - LRU: 11,84 ns/op (84,44 Mops/s), delež zamujanj 26,88 %
  - Razmerje časa izvedbe: 1,00-kratno, delež zamujanj je nižji za 3,49 odstotne točke
- Zmogljivost 16384, zgornja meja teže 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), delež zamujanj 24,42 %
  - LRU: 12,36 ns/op (80,90 Mops/s), delež zamujanj 25,40 %
  - Razmerje pospeška: 1,06-kratno, delež zamujanj je nižji za 0,98 odstotne točke

## Značilnosti

- Strogo ohranja obe nespremenljivki: `len() <= max_entry()` in `weight() <= max_weight()`
- Konstrukcija zavrne ničelno omejitev in omejitev števila vnosov, ki presega `u32::MAX`; pri zapisu ali posodobitvi se zavrne teža, ki presega `max_weight`, ob neuspehu pa se obstoječe stanje predpomnilnika ne spremeni
- Pot pri zadetku ne zahteva preurejanja verig niti dodatnih alokacij na kupu; podpira tudi poizvedbe z izposojenimi ključi
- Zagotavlja vmesnik za vpis prek povratnega klica `insert_on_evict`, ki se izognje alokaciji `Vec` na pogostih poteh izločanja
- Podpira vnose z ničelno težo, ki so še vedno omejeni z največjim številom vnosov
- Spomnina se ponovno uporablja prek verige prostih rež; `shrink_to_fit` lahko odstrani prazne reže na koncu in stisne indeks
- Čista implementacija v Rustu, brez `unsafe`

## Primer uporabe

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Označimo page:1 kot dostopanega, da mu pregled za izločanje zagotovi drugo priložnost.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Po vstavitvi page:4 skupna teža preseže zgornjo mejo (1200 > 1024), zato se izloči nedostopani page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Zapis, pri katerem teža preseže zgornjo mejo, se zavrne in obstoječih vnosov ne spremeni.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Opis vmesnikov

- `WSieve`: glavni predpomnilnik
  - Konstrukcija in stanje: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Poizvedbe: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Zapis in brisanje: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: rezultat funkcije `insert`, ki vsebuje `replaced` in `evicted_li`
- `Iter`: iterater, ki po vrsti od najnovejšega do najstarejšega prehaja skozi obstoječe vnose, ne da bi spreminjal oznake dostopa
- `Error`: nabor napak (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), ki implementirata `Display` in `core::error::Error`
