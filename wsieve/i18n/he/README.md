# wsieve

ספריית מטמון דחוסה בעלת שתי מגבלות (מספר פריטים ומשקל כולל), המבוססת על אלגוריתם ההדחה SIEVE (NSDI 2024), ותומכת ב־`no_std` וב־`alloc`.

בפנים נעשה שימוש במערך חריצים יחיד לאחסון המפתחות, הערכים, המשקלים, סימני הגישה וקישורי התור, בשילוב עם `HashTable<u32>` של [hashbrown](https://crates.io/crates/hashbrown) ו־`IHasher` של [ihash](https://crates.io/crates/ihash) לאינדוקס החריצים. כל מפתח מאוחסן פעם אחת בלבד; קליעת קריאה מגדירה רק את הביט `visited` ולא מזיזה צומת רשימה מקושרת. מחוון ההדחה `hand` סורק מהקצה הישן ביותר לעבר הקצה החדש ביותר ומעניק לפריטים שכבר נגישו הזדמנות שנייה.

## הערכת ביצועים

סביבת הבדיקה היא Apple M2 Max, באמצעות קובץ התצורה `bench` (אופטימיזציה בעת הפעלת לנקינג מלא), בהשוואה ל־LRU דו־כיווני מבוסס רשימה מקושרת עם אותה טבלת האש בסיס, תחת התפלגות Zipf (מרחב מפתחות פי שמונה מהקיבולת, 200,000 פעולות).

- קיבולת 4096, מגבלת משקל 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), שיעור פגיעות 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), שיעור פגיעות 26.88%
  - יחס זמני: 1.00, ירידה של 3.49 נקודות אחוז בשיעור הפגיעות
- קיבולת 16384, מגבלת משקל 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), שיעור פגיעות 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), שיעור פגיעות 25.40%
  - יחס האצה: 1.06, ירידה של 0.98 נקודות אחוז בשיעור הפגיעות

## תכונות

- לשמור בקפידה על שני האינווריאנטים: `len() <= max_entry()` ו־`weight() <= max_weight()`
- הקונסטרוקטור דוחה הגבלת אפס וגיליון עליון לרשימה העולה על `u32::MAX`; כתיבה או עדכון דוחים משקל העולה על `max_weight`, ובכישלון לא נעשים שינויים במצב המטמון הקיים
- במסלול הפגיעה: ללא סידור מחדש של הרשימה הקשורה וללא הקצאה נוספת בגל; תומך בחיפוש לפי מפתח מושאל
- מספק ממשק כתיבה עם callback בשם `insert_on_evict`, הממעיט מהקצאת `Vec` במסלול הגריסה בתדירות גבוהה
- תומך ברישום במשקל אפס, עדיין כפוף להגבלת מספר הרישומים
- מאפשר שימוש חוזר בזיכרון באמצעות רשימה קשורה של תאים פנויים; `shrink_to_fit` שולף תאים ריקים בסיום ומדלדל את האינדקס
- מימוש Rust בטוח לחלוטין, ללא `unsafe`

## הדגשת שימוש

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // סימון page:1 כנראה; סריקת הגריסה שומרת לו הזדמנות שנייה.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // לאחר הכנסת page:4, המשקל הכולל עולה על הגבלה (1200 > 1024); גורש page:2 שלא נגע.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // כתיבה העולה על הגבלת המשקל נדחתה ואינה משנה רישומים קיימים.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## תיאור ממשקים

- `WSieve`: גוף המטמון
  - בנייה ומצב: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - שאילתות: `get`, `get_mut`, `peek`, `contains`, `iter`
  - כתיבה ומחיקה: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: תוצאת השבתה של `insert`, כוללת `replaced` ו־`evicted_li`
- `Iter`: איתר המפעיל על רישומים נותרים בסדר מהחדש ישן, ללא שינוי סימני הגישה
- `Error`: ערך טופולוגי של שגיאות (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), ממשל `Display` ו־`core::error::Error`
