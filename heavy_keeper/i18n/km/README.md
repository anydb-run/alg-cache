# heavy_keeper

កម្មវិធីតាមដានគន្លឹះក្តៅក្នុងអង្គចងចាំរស់នៅ សម្រាប់បរិយាកាស `no_std` អនុវត្តក្បួនដោះស្រាយបន្ថយអិចស្ប៉ូណង់ស្យែលរបស់ HeavyKeeper។

ផ្ទុកអត្តសញ្ញាណ និងចំនួនក្នុងតារាងថង SoA ទំហំថេរ រួមជាមួយហ៊ីបអប្បបរមាមានដែនកំណត់ ដើម្បីរក្សា Top-K ការសរសេរគន្លឹះត្រជាក់មិនតម្រូវឱ្យមានការចែកចាយហ៊ីបទេ។

គាំទ្រការបង្កើនល្បឿនការបន្ថយ និងការប៉ាន់ប្រមាណតាមបណ្តុំ តាមរយៈ [fearless_simd](https://crates.io/crates/fearless_simd) ការគណនាហាសប្រើ [ihash](https://crates.io/crates/ihash)។

${ ./bench.md }

## លក្ខណៈពិសេស

- ការប្រើប្រាស់មាតិកាថេរ៖ តារាងប្រអប់ផ្ទុក `fp_li` និង `count_li` ដាច់ដោយឡែក បរិមាណតារាង និងខ្នង Top-K ត្រូវបានកំណត់រួចនៅពេលបង្កើត
- ការរលត់អិចស្បូណង់ស្យែល៖ គណនាប្រូបាបរលត់ដោយក្រឡាស្តារចំណុចថេរនៅពេលកក់មុខ មានប្រភពកម្មវិធីបោគច្នៃ `xorshift64*` កំណត់ជាមុនក្នុងខ្លួន គ្មានការគណនាចំណុចរើសនៅពេលរត់
- គន្លឹះត្រជាក់គ្មានការផ្ទុក៖ ផ្ទុកបន្ទំប៉្យាទឹកកាត់របស់គន្លឹះតែក្នុងករណីគន្លឹះចូល ឬជំនួសក្នុងកុំផ្លាទាបបំផុតដែលមានព្រំដែន
- វ៉ិចទ័រអាចផ្ទេរ៖ ប្រើ `fearless_simd` ដើម្បីប្រតិបត្តិការរលត់ពាក់កណ្តាលជីវិតជាច្បាប់ និងការប៉ាន់ស្មានប្រេកង់ជាច្បាប់ ពេលបិទ `std` នឹងថយក្រោយទៅការអនុវត្តស្គាលាសស្វ័យប្រវេន្ត
- គ្មានកូដមិនសុវត្ថិភាព៖ សរសេរដោយ Rust សុវត្ថិភាពសុទ្ធ ប៉ារ៉ាម៉ែត្រព្រំដែនលើសត្រូវបានក្រាប់បត់ស្វ័យប្រវេន្ត មិនជំរុញ panic

## ការបង្ហាញការប្រើប្រាស់

```rust
use heavy_keeper::HeavyKeeper;

fn main() {
  let mut tracker = HeavyKeeper::with_k(3);

  for _ in 0..50 {
    tracker.record(b"hot:home");
  }
  for _ in 0..30 {
    tracker.record(b"hot:search");
  }
  for _ in 0..15 {
    tracker.record(b"hot:profile");
  }
  for i in 0..200u32 {
    let key = format!("cold:{i}");
    tracker.record(key.as_bytes());
  }

  // បង្ហាញបរិមាណតារាងថេរ កម្រិតកុំផ្លា និងតម្លៃប៉ាន់ស្មានគន្លឹះតែមួយ
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // ប៉ាន់ស្មានជាច្បាប់សំណុំហាសដែលបានគណនាជាមុន
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // បង្ហាញគន្លឹះក្តៅតាមលំដាប់ថយចុះតាមតម្លៃរាប់
  println!("top_li        : {:?}", tracker.top_li());

  // ធ្វើការរលត់ពាក់កណ្តាលជីវិតទាំងមូល រួចសម្អាតដើម្បីប្រើឡើងវិញ
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## ការពណ៌នាអ៊ីនធឺហ្វេស

- `HeavyKeeper::new(k, width, depth)`：បង្កើត tracker ដែលមាន Top-K អតិបរមា ទទឹង bucket និងជម្នាន់ ដែលបានកំណត់; ទទឹង និងជម្នាន់ ត្រូវបាន clamp ដោយស្វ័យប្រវត្តិ ទទឹង ត្រូវបានបង្គត់ឡើងទៅជាគ្រាដនៃ ២
- `HeavyKeeper::with_k(k)`：បង្កើត tracker ដោយប្រើការកំណត់ L1 resident លំនាំដើម
- `record(key)`：គណនា hash ហើយកត្តាសង់ពិពណ៌នា key លេចធ្លេចម្តង ទិញមកអត្រាប៉ាន់ស្មានបច្ចុប្បន្ន
- `record_with_hash(hash, key)`：ប្រើ hash ដែលបានគណនាមុនក្នុងការកត្តាសង់ពិពណ៌នា key លេចធ្លេច គ្រាន់តែ access min-heap ពេល key អាចចូល Top-K
- `record_hash(hash)`：គ្រាន់តែ update បរិមាណរាប់ bucket table មិនប៉ះ Top-K heap
- `estimate(key)`：ទិញមកអត្រាប៉ាន់ស្មានបច្ចុប្បន្ននៃ key
- `estimate_hash(hash)`：ទិញមកអត្រាប៉ាន់ស្មានតាម hash ដែលបានគណនាមុន
- `estimate_batch(hash_li, out)`：ប៉ាន់ស្មានបរិមាណ hash ជាច្រើន ដោយប្រើ vectorization នៅក្នុងកម្រិត prefix រួម
- `decay_all()`：ប្រើ `fearless_simd` ដើម្បី shift right បរិមាណ bucket និង Top-K ទាំងអស់ ហើយ delete ធាតុដែលត្រឡប់ទៅសូរ
- `decay_all_scalar()`：ការបន្ថាពាក់ព័ន្ធការដាក់ឆ្លង scalar សម្រាប់ reference ប្រើសម្រាប់ verify ពាក់ព័ន្ធ
- `top_li()`：ទិញមក slice នៃ hot keys និង count ដែលត្រូវបាន sort ពីខ្ពស់ទៅទាបតាមអត្រាប៉ាន់ស្មាន
- `min_top_count()`：ទិញមក count ទាបបំផុតនៃ min-heap ដែលពេញ ទិញមកសូរនៅពេលមិនពេញ ឬអតិបរមាជាសូរ
- `clear()`：បំបាត់ bucket table Top-K និងស្ថានភាព random source
- `memory_bytes()`：ទិញមក capacity byte ថេរនៃ bucket table និង Top-K slot មិនរាប់បញ្ចូល byte ដែលមានអត្តបទ នៃ hot keys ដែលបានរក្សាទុក
