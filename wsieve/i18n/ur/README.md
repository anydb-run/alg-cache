# wsieve

SIEVE اخراج الگورتھم (NSDI 2024) پر مبنی کمپیکٹ دوحدی حد (اندراجات کی تعداد اور کل وزن) کیش لائبریری، `no_std` اور `alloc` کی حمایت کرتی ہے۔

اندرونی طور پر ایک واحد سلاٹ ایری میں کلید، قدر، وزن، رسائی نشان اور صف لنکس محفوظ کیے جاتے ہیں، [hashbrown](https://crates.io/crates/hashbrown) کے `HashTable<u32>` اور [ihash](https://crates.io/crates/ihash) کے `IHasher` کے ذریعے سلاٹس کو انڈیکس کیا جاتا ہے۔ ہر کلید صرف ایک بار ذخیرہ کی جاتی ہے؛ پڑھنے پر ہٹ صرف `visited` سیٹ کرتا ہے، لنکڈ لسٹ نود نہیں ہلاتا۔ اخراج کارسنل `hand` قدیم سے تازہ طرف اسکین کرتا ہے، رسائی شدہ اندراجات کو دوسرا موقع دیتا ہے۔

## کارکردگی کا جائزہ

جائزہ ماحول Apple M2 Max ہے، `bench` کنفیگ فائل (مکمل لنک پر آپٹمائزیشن فعال) استعمال ہوتی ہے، Zipf تقسیم (کلید اسپیس گنجائش کی آٹھ گنا، دوسو ہزار آپریشنز) پر اسی بنیادی ہیش ٹیبل والے بائیڈائریکٹڈ لنکڈ لسٹ LRU سے موازنہ کیا گیا ہے۔

- گنجائش 4096، وزن کی حد 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s)، میس ریٹ 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s)، میس ریٹ 26.88%
  - وقت کا تناسب: 1.00 گنا، میس ریٹ میں 3.49 فیصد کی کمی
- گنجائش 16384، وزن کی حد 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s)، میس ریٹ 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s)، میس ریٹ 25.40%
  - تیز رفتاری کا تناسب: 1.06 گنا، میس ریٹ میں 0.98 فیصد کی کمی

## خصوصیات

- `len() <= max_entry()` اور `weight() <= max_weight()` کی دہری عدم تبدیلی کو سختی سے برقرار رکھتا ہے
- کنسٹرکٹر صفر حد اور `u32::MAX` سے تجاوز کرنے والی اندراجات کی حد کو مسترد کرتا ہے؛ لکھنے یا اپڈیٹ میں `max_weight` سے تجاوز کرنے والا وزن مسترد کیا جاتا ہے، اور ناکامی پر موجودہ کیش کی حالت تبدیل نہیں ہوتی
- ہٹ کے راستے میں صفر لنکڈ لسٹ ترتیب تبدیلی، صفر اضافی ہیپ اlocation؛ قرضے والی کلیدوں سے پوچھ گچھ کی حمایت
- کال بیک لکھنے کا انٹرفیس `insert_on_evict` فراہم کرتا ہے، اعلیٰ تعدد اخراج راستے میں `Vec` کی اlocation سے بچاؤ
- صفر وزن والے اندراجات کی حمایت، ابھی بھی اندراجات کی حد سے جڑے ہوئے
- کھلے سلاٹس کی لنکڈ لسٹ کے ذریعے میموری بحالی، `shrink_to_fit` ذیل خالی سلاٹس کو واپس لے سکتا ہے اور انڈیکس کو منکم کر سکتا ہے
- خالص محفوظ Rust عمل، صفر `unsafe`

## استعمال کی نمائش

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1 کو رسائی شدہ کے طور پر نشان زد کیا جاتا ہے، اخراج اسکین اسے دوسرا موقع دیتی ہے۔
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // page:4 کی شامل کرنے پر کل وزن حد سے تجاوز کر جاتا ہے (1200 > 1024)، رسائی نہ شدہ page:2 اخراج ہو جاتا ہے۔
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // وزن کی حد سے تجاوز کرنے والا لکھنا مسترد کیا جاتا ہے، اور موجودہ اندراجات تبدیل نہیں ہوتے۔
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## انٹرفیس کی وضاحت

- `WSieve`: کیش کا مرکزی حصہ
  - کنسٹرکشن اور حالت: `try_new`، `max_entry`، `max_weight`، `len`، `is_empty`، `weight`
  - پوچھ گچھ: `get`، `get_mut`، `peek`، `contains`، `iter`
  - لکھنا اور حذف کرنا: `insert`، `insert_on_evict`، `remove`، `evict_one`، `trim_to_weight`، `trim_to_len`، `clear`، `shrink_to_fit`
- `InsertOut`: `insert` کا واپس نتیجہ، `replaced` اور `evicted_li` شامل ہیں
- `Iter`: تازہ سے قدیم ترتیب میں مقیم اندراجات پر گھومنے والا iterator، رسائی نشان نہیں بدلتا
- `Error`: غلطی انم (`ZeroLimit`، `WeightExceedsMax`، `WeightOverflow`، `CapacityOverflow`)، `Display` اور `core::error::Error` کی اداکاری کرتا ہے
