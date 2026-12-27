# wsieve

کتابخانهٔ کشیِ فشرده با دو سقف (تعداد اقلام و وزن کل) بر پایهٔ الگوریتم حذف SIEVE (NSDI 2024) که از `no_std` و `alloc` پشتیبانی می‌کند.

از نظر داخلی، یک آرایهٔ تک‌اسلاتی برای نگهداری کلید، مقدار، وزن، نشانگر دسترسی و پیوندهای صف به‌کار می‌رود و اسلات‌ها با `HashTable<u32>` از [hashbrown](https://crates.io/crates/hashbrown) و `IHasher` از [ihash](https://crates.io/crates/ihash) نمایه می‌شوند. هر کلید تنها یک‌بار ذخیره می‌شود؛ در برخوردِ خواندن فقط بیت `visited` تنظیم می‌شود و گرهٔ لیست پیوندی جابه‌جا نمی‌شود. نشانگر حذف `hand` از انتهای قدیمی‌ترین به سوی انتهای جدیدترین اسکن می‌کند و به اقلامِ پیش‌تر دیده‌شده فرصت دوم می‌دهد.

## ارزیابی عملکرد

محیط ارزیابی Apple M2 Max است و از پیکربندی `bench` (بهینه‌سازی هنگام لینک‌سازی کامل) استفاده می‌شود. در شرایط توزیع Zipf (فضای کلید هشت‌برابر ظرفیت، دویست‌هزار عملیات)، با LRUِ لیست پیوندی د

- ظرفیت 4096، سقف وزن 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s)، نرخ عدم برخورد 23.39٪
  - LRU: 11.84 ns/op (84.44 Mops/s)، نرخ عدم برخورد 26.88٪
  - نسبت زمان: 1.00 برابر، کاهش نرخ عدم برخورد 3.49 واحد درصدی
- ظرفیت 16384، سقف وزن 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s)، نرخ عدم برخورد 24.42٪
  - LRU: 12.36 ns/op (80.90 Mops/s)، نرخ عدم برخورد 25.40٪
  - نسبت سرعت: 1.06 برابر، کاهش نرخ عدم برخورد 0.98 واحد درصدی

## ویژگی‌ها

- حفظ دقیق دو قانون ثابت `len() <= max_entry()` و `weight() <= max_weight()`
- سازنده از سقف صفر و سقف ورودیِ بالاتر از `u32::MAX` جلوگیری می‌کند؛ نوشتن یا به‌روزرسانی از وزنی فراتر از `max_weight` رد می‌شود و در صورت شکست، وضعیت فعلی کش دست‌نخورده می‌ماند
- در مسیر برخورد، بدون چرخش دوبارهٔ فهرست زنجیری و بدون تخصیص اضافی پویا؛ پشتیبانی از استعلام با کلید ارجاعی
- ارائهٔ رابط نوشتن با تابع بازگشتی `insert_on_evict`، که در مسیر دفع پرتکرار از تخصیص `Vec` جلوگیری می‌کند
- پشتیبانی از ورودی‌های با وزن صفر، همچنان تحت محدودیت سقف تعداد ورودی
- بازتولید حافظه از طریق فهرست زنجیری اسلات‌های خالی؛ `shrink_to_fit` اسلات‌های خالی انتهایی را بازیابی و ایندکس‌ها را فشرده می‌کند
- پیاده‌سازی کاملاً امن Rust، بدون هیچ بخش `unsafe`

## نمونهٔ استفاده

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1 را به‌عنوان دیده‌شده علامت‌گذاری می‌کند تا هنگام اسکن دفع، فرصت دوبارهٔ آن حفظ شود.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // پس از درج page:4، وزن کل از سقف عبور می‌کند (1200 > 1024) و page:2ِ ندیده‌شده دفع می‌شود.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // نوشتن‌هایی که از سقف وزن عبور کنند رد می‌شوند و ورودی‌های موجود را تغییر نمی‌دهند.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## توضیح رابط‌ها

- `WSieve`: بدنهٔ اصلی کش
  - ساخت و وضعیت: `try_new`، `max_entry`، `max_weight`، `len`، `is_empty`، `weight`
  - استعلام: `get`، `get_mut`، `peek`، `contains`، `iter`
  - نوشتن و حذف: `insert`، `insert_on_evict`، `remove`، `evict_one`، `trim_to_weight`، `trim_to_len`، `clear`، `shrink_to_fit`
- `InsertOut`: نتیجهٔ بازگشتی `insert`، شامل `replaced` و `evicted_li`
- `Iter`: تکرارکننده‌ای که ورودی‌های ساکن را از جدید به قدیمی پیمایش می‌کند و علامت دسترسی را تغییر نمی‌دهد
- `Error`: تعداد خطا (`ZeroLimit`، `WeightExceedsMax`، `WeightOverflow`، `CapacityOverflow`)، پیاده‌سازی `Display` و `core::error::Error`
