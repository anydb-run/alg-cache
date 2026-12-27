# heavy_keeper

מסלול עקוב גישה למפתח־חם ב־זיכרון תמיד־שקוע, הממונה לסביבות `no_std`, המבצֵע את אלגוריתם ההתאפסן האקספוננציאלי של HeavyKeeper.

אחסון טביעות אצבע ותא־מספרים בטבלת מקלעי SoA בגודל קבוע, בשילוב עם ערימת־מינימום מוגבלת שמחזיקה את ה־Top־K; כתיבה של מפתח־קר מסתמכת על אפס הוצאות סריקה מה־heap.

תומכת בהאצת התאפסן כבד וערכים אומדניים כבד דרך [fearless_simd](https://crates.io/crates/fearless_simd); חישוב ההאש־ית מבוסס [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## תכונות

- דרישת זיכרון קבועה: טבלת המקלעים שומרת את `fp_li` ו־`count_li` בנפרד; קיבולת הטבלה ומספר תאי ה־Top־K נקבעים בעת היצירה
- התאפסן אקספוננציאלי: חשבון הסיקו־גורם מבוסס טבלת־ניצן בקוד קומפילציה, עם מקור אקראי־מדומה דטרמיניסטי `xorshift64*` מובנה, ללא תפעול נקוד צף בריצה
- מפתח־קר באפס שיוך: עותק תוו־מפתח מיוּצג רק בעת כניסת המפתח או החלפתו בערימת־המינימום המוגבלת
- ווקטוריסציה ניידת: ביצוע התאפסן חצ־חיים והאומדן התדירויות המוּלֵת דרך `fearless_simd`; כאשר `std` כבוי, מפעיל אוטומטית את הביצוע הסקלרי
- אפס קוד בל־בטוח: נכתב ב־Rust בטוח לטו־הכולל, פאראמטרים חוץ־גבול מוכָּה אוטומטית, לא מפעיל פאניקה

## דגמי שימוש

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

  // הדפסת קיבולת הטבלה הקבועה, אשף ההַעֲזִיר והערך האומדני למפתח יחיד
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // אומדן המוּלֵת של קבוצת ה־Hashes משוחזבים מראש
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // הדפסת מפתחות חמים בסדר יורד לפי ערך התא־מספרים
  println!("top_li        : {:?}", tracker.top_li());

  // חצ־חיים כוללית וניקוי לחזרה לשימוש
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## תיאור הממשק

- `HeavyKeeper::new(k, width, depth)`: יוצר מאתר־עקיבה עם גג Top־K, רוחב מקלע ומספר שורות נתונים; רוחב ומספר שורות מתוקְּנים אוטומטית, רוחב מעוגל כלפי מעלה לא־מעריך של 2
- `HeavyKeeper::with_k(k)`: יוצר מאתר־עקיבה עם הגדרת־הברר L1 קבועה
- `record(key)`: מחשב Hash ומרשם מופע אחד של המפתח, מחזיר את תדירות האומדן הנוכחית
- `record_with_hash(hash, key)`: מרשם מופע מפתח באמצעות Hash משוחזב מראש; פונה לערימת־המינימום רק אם המפתח עשוי להיכנס ל־Top־K
- `record_hash(hash)`: מעדכן רק את התא־מספרים בטבלת המקלעים, לא נוגע בערימת ה־Top־K
- `estimate(key)`: מחזיר את תדירות האומדן הנוכחית של המפתח
- `estimate_hash(hash)`: מחזיר תדירות אומדן על־פי Hash משוחזב מראש
- `estimate_batch(hash_li, out)`: אומדן תדירות Hashes המוּלֵת והמו־וֶקְטוֹרִי בטווח קידּוּם משותף
- `decay_all()`: באמצעות `fearless_simd` מפעיל הזזת־ימין כוללת של תא־המספרים וה־Top־K (חצי), ומסיר פריטים שהפכו לאפס
- `decay_all_scalar()`: הביצוע הסקלרי־המְצַיֵן של חצ־החיים הכללי, לשימוש ב־אימות השוואתי
- `top_li()`: מחזיר מְ־Slice של מפתחות חמים ותא־מספרים their ממוינים בסדר יורד לפי תדירות האומדן
- `min_top_count()`: מחזיר את התא־מספר המינימלי בערימה המלאה; מחזיר אפס כאשר הערימה אינה מלאה או שהגג הוא אפס
- `clear()`: מרוקן את טבלת המקלעים, את ה־Top־K ואת מצב מקור־האקראי
- `memory_bytes()`: מחזיר את קיבולת הבָּייטים הקבועה של טבלת המקלעים ותאי ה־Top־K, ללא תוכן־הבּייטים בגודל־משתנה של מפתחות־חמים שמורים
