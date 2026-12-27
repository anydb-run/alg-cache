# wsieve

Þjappað skyndiminnissafn með tvöföldum mörkum (fjöldi færslna og heildarþyngd) byggt á SIEVE-útrýmingaralgríminu (NSDI 2024), sem styður `no_std` og `alloc`.

Innilega er notuð ein hólfafylki til að geyma lykla, gildi, þyngd, aðgangsmerkingu og biðtölutengla, ásamt `HashTable<u32>` frá [hashbrown](https://crates.io/crates/hashbrown) og `IHasher` frá [ihash](https://crates.io/crates/ihash) til að vísa í hólfin. Hver lykill er geymdur aðeins einu sinni; við lestur sem hittir er aðeins `visited` flaggað og tengdlistahnútum ekki hreyft; útrýmingarbendillinn `hand` skannar frá elsta enda til nýjasta enda og gefur færslum sem hafa verið sóttar annað tækifæri.

## Afkastamæling

Matumhverfið er Apple M2 Max, með `bench` stillingarskrá (þar sem fullri tengslatímafærslu er virkjað), og borin er saman tvístefnulista-LRU við sama undirliggjandi hassitöflu undir Zipf-dreifingu (lyklarými sem er átta sinnum getan, tvö hundruð þúsund aðgerðir).

- Rými 4096, hámarksþyngd 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), misshlutfall 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), misshlutfall 26.88%
  - Tímahlutfall: 1.00 sinnum, misshlutfall lækkar um 3.49 prósentustig
- Geta 16384, þyngdarþak 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), misstíðni 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), misstíðni 25.40%
  - Hraðaaukning: 1.06x, misstíðni lækkaði um 0.98 prósentustig

## Eiginleikar

- Viðheldur strangt tveimur óbreytanlegum skilyrðum `len() <= max_entry()` og `weight() <= max_weight()`
- Bygging hafnar núllmörkum og færslumarki sem fer yfir `u32::MAX`; skrifun eða uppfærsla hafnar þyngd sem fer yfir `max_weight`, og við mistök er núverandi skyndiminnisástandi ekki breytt
- Hitaleið: engin endurröðun tengdralista, engin viðbótar hrúgaldsúthlutun; styður uppflettingu með lánuðum lykli
- Veitir skrifviðmót með bakkalli `insert_on_evict` til að forðast úthlutun á `Vec` í útrýmingarslóð með mikilli tíðni
- Styður færslur með núllvægi, en þær eru enn bundnar við hámarksfjölda færslna
- Endurnýtir minni með tengdum lista yfir laus hólf; `shrink_to_fit` getur endurheimt tóm hólf við hala og þjappað vísitölum
- Hrein örugg Rust-útfærsla, ekkert `unsafe`

## Notkunardæmi

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Merkja page:1 sem heimsótta og geyma annað tækifæri handa henni við brottvísunarskönnun.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Eftir að page:4 er sett inn fer heildarþyngdin yfir hámarkið（1200 > 1024）og ósótta page:2 er vísað út.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Skrif sem fara yfir þyngdarhámarkið eru hafnað og breyta ekki núverandi færslum.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Lýsing á viðmóti

- `WSieve`: aðalhlutur skyndiminnis
  - Smíðun og staða: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Fyrirspurnir: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Innsetning og eyðing: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: skilaniðurstaða `insert`, inniheldur `replaced` og `evicted_li`
- `Iter`: endurtaki sem fer í gegnum dvalarfærslur í röð frá nýjustu til elstu, breytir ekki aðgangsmerki
- `Error`: villuupptalning (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), útfærir `Display` og `core::error::Error`
