# s3fifo

מטמון זיכרון חד־תהליכי S3-FIFO העמיד לזיהום סריקות, המחויב לפי משקל בבתים.

מבוסס על מבנה שלושת התורים של S3-FIFO (תור small קולט סריקות רציפות חד־פעמיות, תור main שומר פריטים חמים בתדירות גבוהה, ותור ghost רושם תקצירים שהודחו מ-small כדי לאפשר קידום ישיר בגישה חוזרת), תוך שמירה קפדנית על כך שסך התפוסה בבתים לא יעלה על המגבלה בעת כתיבה והדחה. בפנים נעשה שימוש באינדקס גיבוב חד־פעמי, בתורים דו־כיווניים פולשניים ובשימוש חוזר במשבצות, כדי להימנע משכפול מפתחות ומחישובי גיבוב חוזרים בנתיב החם.

## דוגמת שימוש

```rust
use s3fifo::S3Fifo;

fn main() {
  // יצירת מטמון עם מגבלה של 1000 בתים (תור small כ-100 בתים, תור main כ-900 בתים).
  let mut cache = S3Fifo::new(1000);

  // כתיבת פריטים חמים וקידום תדירות הגישה באמצעות get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek קורא רק את הערך ואינו מגדיל את תדירות הגישה.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // סריקה רציפה חד־פעמית ממלאת את תור small ואינה מדיחה פריטים חמים מתוך main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // הקטנת התקציב בזמן ריצה; החלק העודף יודח מיד לפי המדיניות.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // מחיקת פריטים יזומה וריקון המטמון.
  let removed = cache.remove(&3);
  println!("removed key 3: {removed:?}");
  cache.clear();
  println!(
    "after clear -> empty: {}, used_byte: {}",
    cache.is_empty(),
    cache.used_byte()
  );
}
```

## תיאור הממשק

- `S3Fifo::new`: יצירת מופע מטמון עם תקציב בתים מרבי מוגדר (הגבול התחתון הוא 1 בית).
- `max_byte` ו-`used_byte`: שאילת מגבלת התקציב הנוכחית ומספר הבתים התפוסים.
- `len` ו-`is_empty`: שאילת מספר הפריטים החיים הנוכחי ומצב ריקות.
- `set_max_byte`: התאמה דינמית של תקציב הבתים והדחה מיידית של פריטים החורגים.
- `get` ו-`peek`: קריאת ערך מהמטמון; `get` מגדיל את מונה התדירות, ו-`peek` אינו משנה את מצב ההדחה.
- `insert`: כתיבה או דריסה של פריט לפי `weight_byte` מפורש; אם פריט בודד חורג מהמגבלה, המפתח הישן נמחק ו-`false` מוחזר.
- `remove` ו-`clear`: הסרת מפתח מוגדר ושחרור ספירת הבתים, או ריקון כל הפריטים ורשומות ה-ghost.

## תלויות

- [ihash](https://crates.io/crates/ihash)
