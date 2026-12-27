# wsieve

Bibliotecă de cache compactă cu dublă limită (număr de intrări și pondere totală), bazată pe algoritmul de eliminare SIEVE (NSDI 2024), care suportă `no_std` și `alloc`.

În interior, se utilizează un singur tablou de sloturi pentru a stoca cheile, valorile, ponderile, marcajele de acces și legăturile din coadă, împreună cu `HashTable<u32>` din [hashbrown](https://crates.io/crates/hashbrown) și `IHasher` din [ihash](https://crates.io/crates/ihash) pentru indexarea sloturilor. Fiecare cheie este stocată o singură dată; la o potrivire de citire, se setează doar bitul `visited`, fără a muta nodurile din lista înlănțuită; indicatorul de eliminare `hand` scanează de la cel mai vechi capăt către cel mai nou, oferind o a doua șansă intrărilor care au fost accesate.

## Evaluarea performanței

Mediul de testare este Apple M2 Max, folosind fișierul de configurare `bench` (cu optimizări activate la legarea completă), comparând LRU cu listă înlănțuită bidirecțională, care folosește aceeași tabelă de hashare de bază, sub o distribuție Zipf (spațiul de chei este de opt ori capacitatea, cu două sute de mii de operații).

- Capacitate 4096, limită de pondere 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), rată de nepotrivire 23,39%
  - LRU: 11,84 ns/op (84,44 Mops/s), rată de nepotrivire 26,88%
  - Raport de timp: 1,00 ori, reducere a ratei de nepotrivire cu 3,49 puncte procentuale
- Capacitate 16384, limită de pondere 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), rată de nepotrivire 24,42%
  - LRU: 12,36 ns/op (80,90 Mops/s), rată de nepotrivire 25,40%
  - Raport de accelerare: 1,06 ori, reducere a ratei de nepotrivire cu 0,98 puncte procentuale

## Caracteristici

- Menține strict cele două invariante: `len() <= max_entry()` și `weight() <= max_weight()`
- La construcție, refuză limitele zero și intrările a căror limită depășește `u32::MAX`; la scriere sau actualizare, refuză ponderile care depășesc `max_weight` și, în caz de eșec, nu modifică starea existentă a cache-ului
- Calea de potrivire nu implică rearanjarea listei înlănțuite și nicio alocare suplimentară pe heap; suportă interogarea prin împrumut de chei
- Oferă o interfață de scriere prin callback `insert_on_evict`, care evită alocarea de `Vec` în căile de eliminare frecvente
- Suportă intrări cu pondere zero, care rămân supuse limitei de număr de intrări
- Reutilizează memoria prin lista înlănțuită a sloturilor libere; `shrink_to_fit` poate recupera sloturile libere din coadă și poate comprima indexul
- Implementare Rust pur sigură, fără `unsafe`

## Exemplu de utilizare

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Marchează page:1 ca fiind accesat, astfel încât să i se păstreze o a doua șansă în timpul scanării de eliminare.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // După inserarea page:4, ponderea totală depășește limita (1200 > 1024), fiind eliminată page:2, care nu a fost accesată.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Scrierile care depășesc limita de pondere sunt refuzate și nu modifică intrările existente.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Descrierea interfețelor

- `WSieve`: corpul principal al cache-ului
  - Construcție și stare: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Interogare: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Scriere și ștergere: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: rezultatul returnat de `insert`, care include `replaced` și `evicted_li`
- `Iter`: iterator care parcurge intrările rezidente în ordine de la cea mai nouă la cea mai veche, fără a modifica marcajele de acces
- `Error`: enumerare de erori (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), care implementează `Display` și `core::error::Error`
