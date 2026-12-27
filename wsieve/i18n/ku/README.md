# wsieve

Pirtûkxaneya pêşandayê ya kompakt bi du sînoran (hejmara ketiyan û giraniya giştî), li ser bingeha algorîtmaya derxistinê ya SIEVE (NSDI 2024), piştgirî dide `no_std` û `alloc`.

Di hundirê xwe de, rêzeke yekane ya şûnan ji bo hilanîna mifte, nirx, giranî, nîşana aksesê û girêdanên rêzê bi kar tîne; ev bi `HashTable<u32>` ya [hashbrown](https://crates.io/crates/hashbrown) û `IHasher` ya [ihash](https://crates.io/crates/ihash) re şûnên indeksê diparêze. Her mifte tenê carekê tê hilanîn; dema ku xwendinê bi serkeftî pêk tê, tenê `visited` tê danîn û girêdana lîsteya girêdayî nayê veguhestin. Nîşanderê derxistinê `hand` ji aliyê kevnartirîn ber bi nûçûrtirîn ve dixe û ji ketiyên hatî aksesêkirin re derfeta duyemîn peyda dike.

## Nirxandina performansê

Jîngeha nirxandinê Apple M2 Max e; pelê mîhengê `bench` tê bikaranîn (optimîzasyon dema girêdana tevahî tê çalak kirin). Di bin belavbûna Zipf de (firehiya mifteyan heşt qat kapasîteyê ye û hejmara operasyonan 200 hezar e), ew bi LRU-ya lîsteya dualî ya ku heman tabloya hashê ya bingehîn bi kar tîne tê berawirdkirin.

- Kapasîte 4096, sînorê jorîn ê giranî 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), rêjeya têkçûnê 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), rêjeya têkçûnê 26.88%
  - Rêjeya demê: 1.00 qat, rêjeya têkçûnê 3.49 xalên sedî kêm bû
- Kapasîte 16384, sînorê jorîn ê giranî 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), rêjeya têkçûnê 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), rêjeya têkçûnê 25.40%
  - Rêjeya bileztirbûnê: 1.06 qat, rêjeya têkçûnê 0.98 xalên sedî kêm bû

## Taybetmendî

- Her du neguherbarên `len() <= max_entry()` û `weight() <= max_weight()` bi tundî diparêze
- Avakirin sînorê sifir û sînorê ketiyan ji `u32::MAX` derbas dibe red dike; nivîsandin an nûvekirina ku giranî ji `max_weight` derbas dibe red dike û di rewşa têkçûnê de rewşa pêşandayê ya heyî naguherîne
- Di rêya têkçûna pêşandayê de tu veguherandina lîsteya girêdayî û tu veqetandina zêde ya heapê tune ye; piştgirî dide lêpirsîna mifteyan bi deynkirinê
- Rûyê nivîsandinê yê callbackê `insert_on_evict` peyda dike, da ku di rêya derxistinê ya bi frekansa bilind de ji veqetandina `Vec` dûr bikeve
- Piştgirî dide ketiyên bi giraniya sifir, lê dîsa jî di bin sînorê hejmara ketiyan de ne
- Bi lîsteya şûnên vala bîranîn ji nû ve tê bikaranîn; `shrink_to_fit` dikare şûnên vala yên dawiyê vegerîne û indeksê biçûk bike
- Pêkanîna Rustê ya bi tevahî ewle, bêyî `unsafe`

## Nîşandana bikaranînê

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1 wekî hatî aksesêkirin nîşan bide, da ku di dema xwendina derxistinê de derfeta duyemîn ji bo wê were parastin.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Piştî ku page:4 tê têxistin, giraniya giştî ji sînorê jorîn derbas dibe (1200 > 1024), ji ber vê yekê page:2 ya ku nehatiye aksesêkirin tê derxistin.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Nivîsandina ku ji sînorê jorîn ê giranî derbas dibe tê redkirin û ketiyên heyî naguherîne.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Şîroveya rûyan

- `WSieve`: laşê sereke yê pêşandayê
  - Avakirin û rewş: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Lêpirsîn: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Nivîsandin û jêbirin: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: encama vegerandina `insert`, ku `replaced` û `evicted_li` dihewîne
- `Iter`: iteratorek ku ketiyên mayî bi rêza ji nûçûrtirîn ber bi kevnartirîn ve derbas dike, bêyî ku nîşanên aksesê biguherîne
- `Error`: rêza xeletiyan (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), ku `Display` û `core::error::Error` pêk tîne
