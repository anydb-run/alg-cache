# wsieve

Llyfrgell caidd dynnog â ffuddsoddi dwbl (nifer y meini a phwysau cyffredinol) seiliedig ar yr algord gaelio SIEVE (NSDI 2024), yn cefnogi `no_std` ac `alloc`.

Yn fewnol, defnyddir un arwydd slotiau i storio allweddau, gwerthoedd, pwysau, marcwyr mynediad a chyswlltiadau ci, ynghyd â `HashTable<u32>` gan [hashbrown](https://crates.io/crates/hashbrown) ac `IHasher` gan [ihash](https://crates.io/crates/ihash) i deilgadu'r slotiau. Mae pob allwedd wedi'i storio unwaith yn unig; mae darllen llwyddiannus yn unig yn gosod y flach `visited`, heb symud noddau'r rhestr gysylltiedig; mae lludyn gaelio `hand` yn gwlaniad o'r pen hynaf at y pen diweddaraf, gan roi ail gyfle i meini a ddefnyddir.

## Arholiad Perfformiad

Yr amgylchedd arholiad yw Apple M2 Max, gan ddefnyddio'r cyffurddiad `bench` (optimeiddio wrth gysylltu llawn), gan gyfoctifo LRU rhestr gysylltiedig ddwyochlog ar yr un haen hash table o dan y dosbarthiad Zipf (gofod allweddol wyth gwaith y cais, dau gant mil o weithiadau).

- Cais 4096, uchafswm pwysau 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), cyfradd methiant 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), cyfradd methiant 26.88%
  - Cymhareb amser: 1.00 gwaith, gostyngiad cyfradd methiant o 3.49 pwynt canran
- Cais 16384, uchafswm pwysau 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), cyfradd methiant 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), cyfradd methiant 25.40%
  - Cymhareb cyflymi: 1.06 gwaith, gostyngiad cyfradd methiant o 0.98 pwynt canran

## Nodweddion

- Cadw'r ddwy ddiwnewidol `len() <= max_entry()` a `weight() <= max_weight()` yn llym
- Mae adeiladu'n gwrthod ffuddsoddi sero a chefnau meini sy'n cwmpasu `u32::MAX`; mae gosiad neu ddiweddaru'n gwrthod pwysau sy'n cwmpasu `max_weight`, a nid yw methiant yn newid cyflwr y caidd presennol
- Llwybr gwrthod heb ail-drefnu'r rhestr gysylltiedig ac heb dychynholl arall; cefnoga ymchwilio trwy allwedd olenedig
- Darperir rhyngwyneb gosiad gwrthgalw `insert_on_evict`, sy'n osgoi dychynholl `Vec` ar y llwybr gaelio am gyfradd uchel
- Cefnoga meini pwysau sero, sy'n parhau i fod dan gyllid uchafswm y meini
- Aildefnyddir gofod trwy rhestr gysylltiedig slotiau gwag; gellir adfer slotiau gwag ar y pen terfyn a gwasgu'r argrif drwy `shrink_to_fit`
- Gweithredu Rust diogel pur, dim `unsafe`

## Dangosdefnydd

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Nodir page:1 fel euiriwyd; cadwyd ail gyfle iddo pan gaelir ei gwlaniad.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Wedi gosiad page:4, mae'r pwysau cyffredinol yn cwmpasu'r uchafswm (1200 > 1024), gan gaelio page:2 heb ei euiriw.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Gwerthiannau sy'n cwmpasu'r uchafswm pwysau a wthodir, heb newid y meini presennol.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Nodiadau Rhyngwyneb

- `WSieve`: prif gornel y caidd
  - Adeiladu a chyflwr: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Ymchwilio: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Gosiad a dileu: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: canlyniad gwrthod `insert`, yn cynnwys `replaced` a `evicted_li`
- `Iter`: dydderydd sy'n taro meini presennol o'r diweddaraf i'r hynaf, heb newid marcwyr mynediad
- `Error`: rhifiad gwall (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), yn gweithredu `Display` a `core::error::Error`
