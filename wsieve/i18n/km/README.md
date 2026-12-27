# wsieve

បណ្ណាល័យ cache ក្រាស់ ដែលមានដែនកំណត់ពីរ (ចំនួនចំណុច និង ទម្ងន់សរុប) ផ្អែកលើអនុវិធីសាស្ត្រ evict SIEVE (NSDI 2024) គាំទ្រ `no_std` និង `alloc`។

ខាងក្នុងប្រើម៉ាស៊ី slot តែមួយសម្រាប់ស្តុក key, value, ទម្ងន់, សញ្ញាសម្គាល់ការចូលប្រើ និង តំណភ្ជាប់ខ្សែង ដោយសម្របសម្រួលជាមួយ `HashTable<u32>` របស់ [hashbrown](https://crates.io/crates/hashbrown) និង `IHasher` របស់ [ihash](https://crates.io/crates/ihash) សម្រាប់ index slot។ គ្រាប់គ្រឹះមួយមួយត្រូវបានស្តុកតែមួយចំណុច ការប្រឈម hit គ្រាន់តែ set សញ្ញា `visited` ដោយមិនរំកិល node ក្នុងខ្សែង; cursor evict `hand` ស្កានពីចុងចាស់បំផុតទៅចុងថ្មីបំផុត ផ្តល់ឱកាសទីពីរដល់ចំណុចដែលបានចូលប្រើ។

## វាយតម្លៃសមត្ថភាព

បរិយាកាសវាយតម្លៃគឺ Apple M2 Max ប្រើ profile `bench` (បើក optimization ពេញលេញពេល link) ប្រៀបធៀបជាមួយ LRU ខ្សែងទ្វេដែលមាន hash table ដូចគ្នា នៅក្រោមច្បាប់ប្រែប្រួល Zipf (កន្លែង key ធំជាង capacity ៨ដង ចំនួនវិធានការ ២០០,០០០)។

- Capacity ៤០៩៦ ដែនកំណត់ទម្ងន់ ១៦៣៨៤៖
  - `wsieve`៖ 11.84 ns/op (84.45 Mops/s) អត្រា miss 23.39%
  - LRU៖ 11.84 ns/op (84.44 Mops/s) អត្រា miss 26.88%
  - មេគុណពេលវេលា៖ 1.00 ដង អត្រា miss ថយចុះ 3.49 ចំណុចភាគរយ
- Capacity ១៦៣៨៤ ដែនកំណត់ទម្ងន់ ៦៥៥៣៦៖
  - `wsieve`៖ 11.68 ns/op (85.62 Mops/s) អត្រា miss 24.42%
  - LRU៖ 12.36 ns/op (80.90 Mops/s) អត្រា miss 25.40%
  - មេគុណឆាប់៖ 1.06 ដង អត្រា miss ថយចុះ 0.98 ចំណុចភាគរយ

## លក្ខណៈ

- រក្សា invariants ទាំងពីរ `len() <= max_entry()` និង `weight() <= max_weight()` ឱ្យត្រឹមត្រូវ
- ការកសាង reject ដែនកំណត់សូន្យ និង ដែនកំណត់ចំណុចដែលលើស `u32::MAX`; ការសរសេរ ឬ ធ្វើចម្លើយ reject ទម្ងន់ដែលលើស `max_weight` ហើយមិនប្តូរដុំទិន្នន័យ cache ដែលមានស្រាប់នៅពេលបរាជ័យ
- ខ្សែង hit គ្មានការរៀបចំខ្សែងម្តងទៀត គ្មានការបង្កពិន្ទុបន្ថែម; គាំទ្រការស្វែងរកដោយ borrow key
- ផ្តល់ interface សរសេរដោយ callback `insert_on_evict` កាត់ការបង្ក `Vec` នៅខ្សែង evict ដែលមានចលនាខ្ពស់
- គាំទ្រចំណុចដែលមានទម្ងន់សូន្យ តែនៅត្រូវខិតខំតាមដែនកំណត់ចំនួនចំណុច
- រៀបចំពិន្ទុដោយខ្សែង slot ទទេ ហើយ `shrink_to_fit` អាចរៀបចំវិញ slot ទទេនៅចុងក្រោយ និងរួមសាស្ត្រ index
- ការកសាង Rust សុវត្ថិភាពពេញលេញ គ្មាន `unsafe` ឡើយ

## ឧទាហរណ៍ការប្រើប្រាស់

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // សម្គាល់ page:1 ថាបានចូលប្រើ ការស្កាន evict នឹងរក្សាឱកាសទី២ដល់វា។
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // ក្រោយពីបញ្ចូល page:4 ទម្ងន់សរុបលើសដែនកំណត់ (1200 > 1024) evict page:2 ដែលមិនបានចូលប្រើ។
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // ការសរសេរដែលលើសដែនកំណត់ទម្ងន់នឹងត្រូវបាន reject ហើយមិនប្តូរចំណុចដែលមានស្រាប់។
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## ការពណ៌នាអ៊ីនទែហ្វេស

- `WSieve`៖ ផ្នែកចម្បងរបស់ cache
  - ការកសាង និង ស្ថានភាព៖ `try_new` `max_entry` `max_weight` `len` `is_empty` `weight`
  - ការស្វែងរក៖ `get` `get_mut` `peek` `contains` `iter`
  - ការសរសេរ និង ការលុប៖ `insert` `insert_on_evict` `remove` `evict_one` `trim_to_weight` `trim_to_len` `clear` `shrink_to_fit`
- `InsertOut`៖ លទ្ធផលត្រឡប់របស់ `insert` មានទាំង `replaced` និង `evicted_li`
- `Iter`៖ អ៊ីតេរេទ័រកាត់ចំណុចដែលមានស្រាប់ពីថ្មីទៅចាស់ ដោយមិនប្តូរសញ្ញាចូលប្រើ
- `Error`៖ enum ករណីខុស (`ZeroLimit` `WeightExceedsMax` `WeightOverflow` `CapacityOverflow`) កាចស្ថាប្តន៍ `Display` និង `core::error::Error`
