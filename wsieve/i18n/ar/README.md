# wsieve

مكتبة ذاكرة مؤقتة مدمجة بحدَّين مزدوجين (عدد العناصر والوزن الإجمالي) تستند إلى خوارزمية الإقصاء SIEVE (NSDI 2024)، وتدعم `no_std` و`alloc`.

تستخدم داخليًا مصفوفة فتحات موحَّدة لتخزين المفاتيح والقيم والأوزان وعلامات الوصول وروابط القوائم، مع دمج `HashTable<u32>` من [hashbrown](https://crates.io/crates/hashbrown) و`IHasher` من [ihash](https://crates.io/crates/ihash) لمفاتيح الفتح. يُخزَّن كل مفتاح نسخةً واحدة فقط؛ عند الإصابة تُضَع `visited` دون نقل عُقد القائمة المرتبطة، بينما يمسح مؤشِّر الإقصاء `hand` من أقدم عنصر إلى أحدث مانحًا فرصة ثانية للعناصر التي زُارت.

## تقييم الأداء

بيئة التقييم Apple M2 Max باستخدام ملفّ تهيئة `bench` (تحسينات مع تجميع شامل)، والمقارنة تتمّ مع LRU قائم على قائمة مرتبطة ثنائية الاتجاه فوق نفس جدول التجزئة الأساسي، تحت توزيع Zipf (مساحة المفاتيح 8 أضعاف السعة، 200,000 عملية).

- سعة 4096، حدّ الوزن الأقصى 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s)، معدل إخفاق الإصابة 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s)، معدل إخفاق الإصابة 26.88%
  - نسبة زمن الاستهلاك: 1.00×، انخفاض في معدل إخفاق الإصابة بمقدار 3.49 نقطة مئوية
- سعة 16384، حدّ الوزن الأقصى 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s)، معدل إخفاق الإصابة 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s)، معدل إخفاق الإصابة 25.40%
  - نسبة التسريع: 1.06×، انخفاض في معدل إخفاق الإصابة بمقدار 0.98 نقطة مئوية

## المزايا

- الحفاظ الصارم على شرطيّتي عدم التغيير: `len() <= max_entry()` و`weight() <= max_weight()`
- ترفض عملية الإنشاء حدودًا صفرية وحدود عناصر تتجاوز `u32::MAX`؛ وترفض عمليات الكتابة أو التحديث أوزانًا تتجاوز `max_weight`، ولا تُعدَّل حالة الكاش القائمة عند الفشل
- مسار الإصابة بدون أي إعادة ترتيب للقوائم المرتبطة وبدون أي تخصيص إضافي على كومة الذاكرة؛ يدعم استعلام المفاتيح المرجعية (borrowed keys)
- يوفر واجهة كتابة مستدعاة `insert_on_evict` لتجنّب تخصيص `Vec` في مسار الإقصاء المتكرر
- يدعم عناصر ذات وزن صفري، مع بقاء خاضعة لحدّ عدد العناصر
- يعيد استخدام الذاكرة عبر قائمة مرتبطة للفتحات الفارغة، ويتيح `shrink_to_fit` استعادة الفتحات الفارغة في نهاية المصفوفة وضغط الفهرس
- تنفيذ Rust آمن بالكامل، بدون أي `unsafe`

## مثال الاستخدام

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // يعلِّم page:1 كمُزار، فيمنحها فرصة ثانية عند مسح الإقصاء.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // بعد إدراج page:4 يتجاوز الوزن الإجمالي الحدَّ الأقصى (1200 > 1024)، فيُقصى page:2 غير المُزار.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // يُرفَض أيّ كتابة تتجاوز حدّ الوزن الأقصى، ولا تُعدَّل العناصر القائمة.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## وصف الواجهات

- `WSieve`: جسم الكاش الأساسي
  - الإنشاء والحالة: `try_new`، `max_entry`، `max_weight`، `len`، `is_empty`، `weight`
  - الاستعلام: `get`، `get_mut`، `peek`، `contains`، `iter`
  - الكتابة والحذف: `insert`، `insert_on_evict`، `remove`، `evict_one`، `trim_to_weight`، `trim_to_len`، `clear`، `shrink_to_fit`
- `InsertOut`: نتيجة إرجاع `insert`، تتضمن `replaced` و`evicted_li`
- `Iter`: مُطوِّر (iterator) يتصفح العناصر المقيمة من الأحدث إلى الأقدم دون تعديل علامات الوصول
- `Error`: تعداد الأخطاء (`ZeroLimit`، `WeightExceedsMax`، `WeightOverflow`، `CapacityOverflow`)، ينفّذ `Display` و`core::error::Error`
