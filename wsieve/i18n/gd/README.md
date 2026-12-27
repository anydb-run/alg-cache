# wsieve

Stòras-cach dùmhail le dà chuingeachadh (àireamh nam mìrean agus cuideam iomlan), stèidhichte air algairim teirmeachaidh SIEVE (NSDI 2024), a tha a' toirt taic do `no_std` agus `alloc`.

Cleachdas e taobh a-staigh aon chlàr shliotan gus iuchraichean, luachan, cuideaman, comharran cothruim agus ceanglaichean sreatha a chumail, còmhla ri `HashTable<u32>` bho [hashbrown](https://crates.io/crates/hashbrown) agus `IHasher` bho [ihash](https://crates.io/crates/ihash) a' toirt innleachd do shliotan. Chan eil ach aon chòpaidh de gach iuchair air a stòradh; nuair a gheibhear buil ann an leughadh, chan eil ach `visited` a' cur suas, gun nòd na sreatha a ghluasad; bidh an comharraiche teirmeachaidh `hand` a' sgrùdadh bhon taobh as sine gu taobh as ùire, a' toirt cothrom dàrna uair do mhìrean a chaidh a ruigsinn.

## Deuchainn coileanaidh

Chaidh an deuchainn a dhèanamh air Apple M2 Max, a' cleachdadh sgrìobhainn-uidheamachaidh `bench` (le optamachadh nuair a chaidh ceangal iomlan a chur air), agus chaidh coimeas a dhèanamh fo sgaoileadh Zipf (farsaingeachd nan iuchraichean ochd uiread de chomas, dà cheud mìle obrachadh) an aghaidh LRU le sreath dhùbailte a' cleachdadh an aon chlàr-hàis mar bhunait.

- Comas 4096, crìoch chuideim 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), ìre mì-bhuil 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), ìre mì-bhuil 26.88%
  - Co-mheas ùine: 1.00 uair, lùghdachadh 3.49 phuing sa cheart ann an ìre mì-bhuil
- Comas 16384, crìoch chuideim 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), ìre mì-bhuil 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), ìre mì-bhuil 25.40%
  - Co-mheas luathachaidh: 1.06 uair, lùghdachadh 0.98 phuing sa cheart ann an ìre mì-bhuil

## Feartan

- Cumaidh e gu teann an dà neo-chaochladaireachd `len() <= max_entry()` agus `weight() <= max_weight()`
- Thèid cruthachadh le crìoch neoni no crìoch mìrean a' dol thairis air `u32::MAX` a dhiùltadh; thèid sgrìobhaidhean no ùrachaidhean aig a bheil cuideam nas motha na `max_weight` a dhiùltadh, agus mura h-èirich e, cha tèid staid làithreach a' chachaidh atharrachadh
- Chan eil ath-òrdachadh sreatha no leasachadh a bharrachd air a' heap ann an slighe buil; tha e a' toirt taic do cheistean le iuchraichean air am fuasgladh
- Tha e a' solarachadh eadar-aghaidh sgrìobhaidh le call-a-steach `insert_on_evict`, a' seachnadh leasachadh `Vec` ann an slighe teirmeachaidh àrd-astar
- Tha e a' toirt taic do mhìrean le cuideam neoni, ach tha iad fhathast fo chuingeachadh na crìoch mìrean
- Ath-chleachdaidh e cuimhne tro shreath de shliotan falamh; faodaidh `shrink_to_fit` na sliotan falamh aig an deireadh a thoirt air ais agus an clàr-inntrigidh a dhlùthachadh
- Buileachadh Rust làn-àrd-ìre, gun `unsafe`

## Demo cleachdaidh

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Comharraich page:1 mar air a ruigsinn, gus cothrom dàrna uair a thoirt dha rè sgrùdadh teirmeachaidh.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Às dèidh page:4 a chur a-steach, bidh an cuideam iomlan a' dol thairis air a' chrìoch (1200 > 1024), agus thèid page:2, nach deach a ruigsinn, a theirmeachadh.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Thèid sgrìobhaidhean a bhios a' dol thairis air a' chrìoch chuideim a dhiùltadh, agus cha tèid atharrachadh sam bith a dhèanamh air na mìrean a bha ann roimhe.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Mìneachadh air an eadar-aghaidh

- `WSieve`: prìomh chorp a' chachaidh
  - Cruthachadh agus staid: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Ceistean: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Sgrìobhadh agus sguabadh às: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: toradh `insert`, a' gabhail a-steach `replaced` agus `evicted_li`
- `Iter`: itearator a tha a' dol tro na mìrean a tha fhathast sa chachaidh bho an fheadhainn as ùire chun an fheadhainn as sine, gun chomharran cothruim atharrachadh
- `Error`: eumaraichte mearachdan (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), a tha a' coileanadh `Display` agus `core::error::Error`
