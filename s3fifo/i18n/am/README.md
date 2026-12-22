# s3fifo

በባይት ክብደት ላይ የተመሠረተ፣ ለስካን ቆጣቸዝ ውጭኛ የሆነ S3-FIFO የአንድ-ጎብን የሜሞሪ ካሽ።

በS3-FIFO ሦስት-መስመር መዋቅር ላይ የተመሠረተ (small መስመር አንድ ጊዜ የሚከናወኑ ቅደም ተከተላዊ ስካኖችን ይማር፣ main መስመር ተደጋጋሚ ያሉ የቁልፍ ነጥቦችን ይጠብቃል፣ ghost መስመር ደግሞ ከsmall ከተሰናበቱ ነጥቦች ማጠቃለያዎችን በመመዝገብ ለዳግም ግብዣ ቀጥተኛ ማራመድን ያስችላል)፣ በመጻፍና በማስወገድ ጊዜ ጠቅላላው የባይት ጥቀም ከውሱኑ እንዳይበልጥ በጥብቅ ይጠብቃል። በውስጡ አንድ ጊዜ የሚከናወን የሃሽ ፍለጋ፣ ጣልቃ የሚገባ ድርብ-አቅጣጫ መስመርና የስሎት ዳግም ጥቀምን ይጠቀማል፤ ይህም በቁልፍ ነጥብ መንገዶች ላይ የቁልፍ ክሎንና ደጋጋሚ የሃሽ ስሌትን ይከላከላል።

## የመጠቀም ምሳሌ

```rust
use s3fifo::S3Fifo;

fn main() {
  // የ1000 ባይት ወሰን ያለውን ካሽ ይፍጠሩ (small መስመር ~100 ባይት፣ main መስመር ~900 ባይት)።
  let mut cache = S3Fifo::new(1000);

  // ቁልፍ ነጥቦችን ይጻፉና በget የመዳሰስ ድግግሞሻቸውን ያሳድ
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek እሴቱን ብቻ ያነባል፣ የመጎብኘት ቆጠራን አይጨምርም።
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // አንድ ጊዜ ተከታታይ ፍተሻ small ወረፋውን ይሞላል፣ በ main ውስጥ ያሉ ተወዳጅ ግቤቶችን አያስወግድም።
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // በሂደት ጊዜ በጀቱን ያሳንሳል፣ ከፍያው ክፍል ወዲያውኑ በፖሊሲው መሠረት ይሰደዳል።
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // ግቤቶችን በአክቲቭ ሰርዞ መሸጎጫውን ያጸዳል።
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

## የኢንተርፌስ ማብራሪያ

- `S3Fifo::new`፦ የተጠቀሰውን ከፍተኛ የባይት በጀት ያለው የመሸጎጫ አካል ይፈጥራል (ዝቅተኛው 1 ባይት ነው)።
- `max_byte` እና `used_byte`፦ የአሁኑን የበጀት ጣሪያ እና የተይዘውን የባይት ብዛት ይጠይቃሉ።
- `len` እና `is_empty`፦ አሁን ያሉትን በሕይወት ያሉ ግቤቶች ብዛት እና ባዶነትን ይጠይቃሉ።
- `set_max_byte`፦ የባይት በጀቱን በተለዋዋጭ ያስተካክላል እና ከፍያውን ግቤቶች ወዲያውኑ ያስወግዳል።
- `get` እና `peek`፦ የመሸጎጫ እሴትን ያነባሉ፤ `get` የድግግሞሽ ቆጠራውን ይጨምራል፣ `peek` የመሰደድ ሁኔታውን አይቀይርም።
- `insert`፦ በግልጽ `weight_byte` መሠረት ግቤት ይጽፋል ወይም ይተካል፤ አንድ ግቤት ከገደቡ ሲበልጥ የድሮውን ቁልፍ ሰርዞ `false` ይመልሳል።
- `remove` እና `clear`፦ የተጠቀሰውን ቁልፍ አስወግዶ የባይት ቆጠራውን ይለቃል፣ ወይም ሁሉንም ግቤቶችና የ ghost መዝገቦችን ያጸዳል።

## ጥገኝነቶች

- [ihash](https://crates.io/crates/ihash)
