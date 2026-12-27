# wsieve

Maktaba ya cache ya msongamano yenye mipaka miwili (idadi ya vitufe na uzito wa jumla), inayotegemea algoriti ya uondolishaji SIEVE (NSDI 2024), inayolung'anga `no_std` na `alloc`.

Ndani, array ya nafasi moja inatumika kuhifadhi keys, values, uzito, alama za kutumwa na viunganishi vya queue, ikichanganyika na `HashTable<u32>` ya [hashbrown](https://crates.io/crates/hashbrown) na `IHasher` ya [ihash](https://crates.io/crates/ihash) kufanya index ya nafasi. Kila key inahifadhiwa mara moja tu; kupata hit huweka tu alama ya `visited` bila kusogeza nodi la linked list; cursor wa uondolishaji `hand` unatumia kutoka mwelekeo wa zamani hadi wa hivi karibuni, ukitoa nafasi ya pili kwa vitufe vilivyotumwa.

## Kipimo cha Mafanikio

Mazingira ya kipimo ni Apple M2 Max, ikitumia faili la `bench` (ikifungua link ya jumla kwa ushirikiano), ikilinganisha na LRU ya linked list ya pandi mbili yenye hash table ile ile ya msingi, chini ya usambazaji wa Zipf (nafasi ya keys mara nane ya uwezo, operesheni 200,000).

- Uwezo 4096, kipimo cha juu cha uzito 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), kiwango cha miss 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), kiwango cha miss 26.88%
  - Ratio ya muda: mara 1.00, kiwango cha miss kimepunguzwa pointi 3.49
- Uwezo 16384, kipimo cha juu cha uzito 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), kiwango cha miss 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), kiwango cha miss 25.40%
  - Ratio ya kasi: mara 1.06, kiwango cha miss kimepunguzwa pointi 0.98

## Sifa

- Kulinda kwa ujasiri sharti lisilobadilika la `len() <= max_entry()` na `weight() <= max_weight()`
- Kujenga hakiita mipaka sifuri na idadi ya vitufe inayozidi `u32::MAX`; kuandika au kurekebisha hakiita uzito unaozidi `max_weight`, na kushindwa halibadili hali ya cache iliyopo.
- Njia ya hit haina rearrangement ya linked list, haina allocation ya heap ya ziada; inashikilia utafutisho kwa key iliyoboroka
- Inatoa callback ya interface ya kuandika `insert_on_evict`, ikapunguza allocation ya `Vec` kwenye njia ya uondolishaji wa mara nyingi
- Inashikilia vitufe vya uzito sifuri, bado zikikabiliwa na kipimo cha idadi ya vitufe
- Kutumia tena hifadhi kwenye queue ya nafasi tupu, `shrink_to_fit` inaweza kurejesha nafasi tupu za mwisho na kufutamatua index
- Tengenezo la Rust salama safi, `unsafe` sifuri

## Mfano wa Matumizi

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Weka page:1 kama imeitwa; wakati wa uhandishi wa uondolishaji, weka nafasi ya pili.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Baada ya kuongeza page:4, uzito wa jumla uzidi kipimo cha juu (1200 > 1024), uondoe page:2 isiyoitwa.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Kuandika linalozidi kipimo cha juu cha uzito litakataliwa, na halibadili vitufe vilivyopo.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Maelezo ya Interface

- `WSieve`: mwinuko wa cache
  - Kujenga na hali: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Utafutisho: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Kuandika na kuondoa: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: matokeo ya `insert`, yakiwa na `replaced` na `evicted_li`
- `Iter`: iterator inayopita vitufe vilivyopanda kutoka mpya hadi zamani, isiyobadilisha alama za kutumwa
- `Error`: enum ya makosa (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), ikilung'anga `Display` na `core::error::Error`
