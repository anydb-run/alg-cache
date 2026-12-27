# wsieve

በ SIEVE ክፈያ አልጎሪዝም (NSDI 2024) ላይ የተመሠረተ የጥብብ ሁለት-ገደብ (የግቤት ቁጥር እና ጠቅላላ ክብደት) የካሽ መጋገሪያ፣ `no_std` እና `alloc` ይደግፋል።

በውስጥ አንድ የአስተናጋጅ ሰንደቆቻ ጡፈት ቁልፍ፣ ዋጋ፣ ክብደት፣ የመጎብኘት ምልክት እና የዛፍ አገናኝ ለመያዝ ይጠቀማል፣ ከ [hashbrown](https://crates.io/crates/hashbrown) `HashTable<u32>` እና ከ [ihash](https://crates.io/crates/ihash) `IHasher` ጋር የመፍለጫ አስተናጋጆችን ያገኛል። እያንዳንዱ ቁልፍ በአንድ ቦታ ብቻ ይቀመጣል፤ መግኘት ከተገኘ `visited`ን ያብራል ብቻ፣ የዛፍ ነጥቦችን አያንቀሳቅስም፤ የክፈያ መሸከሪያ `hand` ከአላማከኛ እስከ አጉልት አጫዒሽ ይቆጣጠራል፣ የተጎበኙ ግቤቶችን ለሁለተኛ ዕድል ይሰጣል።

## የፍጥነት ልኬት

የሙከራ አካባቢ Apple M2 Max ነው፣ `bench` የአሰራር ፋይል (በሙሉ ኮሊክ ጊዜ ላይ ማሻሻያ) ይጠቀማል፣ በ Zipf ስርጭት (የቁልፍ ቦታ ከቅልጥነት ስምንት እጥፍ፣ ልዩ ተግባር 200,000) ከተመሠገብኛ መሠረታዊ ሃሾች ቻፍታ ጋር ያለ የሁለት-አቅጣጫ ዛፍ LRUን ይነጻጸራል።

- ቅልጥነት 4096፣ ክብደት ወሰን 16384፦
  - `wsieve`፦ 11.84 ns/op (84.45 Mops/s)፣ ያልተገኘ ምደባ 23.39%
  - LRU፦ 11.84 ns/op (84.44 Mops/s)፣ ያልተገኘ ምደባ 26.88%
  - የጊዜ ሬሾ፦ 1.00 ሴረ፣ ያልተገኘ ምደባ በ 3.49 መቶኛ ተቀንሷል
- ቅልጥነት 16384፣ ክብደት ወሰን 65536፦
  - `wsieve`፦ 11.68 ns/op (85.62 Mops/s)፣ ያልተገኘ ምደባ 24.42%
  - LRU፦ 12.36 ns/op (80.90 Mops/s)፣ ያልተገኘ ምደባ 25.40%
  - የፍጥነት ሬሾ፦ 1.06 ሴረ፣ ያልተገኘ ምደባ በ 0.98 መቶኛ ተቀንሷል

## ገለባገሎች

- `len() <= max_entry()` እና `weight() <= max_weight()` ሁለት ቋሚ ገደቦችን በጥብቅ ይጠብቃል
- መፈጠር ዜሮ ገደብ ከሆነ ወይም ከ `u32::MAX` የሚሻገር የግቤት ገደብን ይገድባል፤ መጻግጃ ወይም ማዘመናት ከ `max_weight` የሚሻገር ክብደትን ይገድባሉ፣ ሲዘረባ ደግሞ የነገ ካሽ ሁኔታን አይቀይሩም
- የመግኘት መንገድ የዛፍ ማስተካከያ የለም፣ ተጨማሪ የጨረሽ ማዋቀር የለም፤ የተሸጋገቡ ቁልፎችን ጥያቄ ይደግፋል
- የመመለሻ መጻግጃ መተዋወቂያ `insert_on_evict` ይሰጣል፣ በብዙ-የክፈያ መንገድ ላይ `Vec` ማዋቀርን ያስወግዳል
- ዜሮ-ክብደት ግቤቶችን ይደግፋል፣ ዲፊዘፋት በግቤት ገደብ ይገደባሉ
- በነጻ አስተናጋጅ ዛፍ ወረፈን ይጠቀማል፣ `shrink_to_fit` የመጨረሻን ባዶ አስተናጋጆችን ይመልሳል እና መፍለጫን ይጥቀሳል
- ንጹህ ደህንነታዊ Rust ትግሣጅ፣ ዜሮ `unsafe`

## ጥቅም ማሳያ

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1 እንደተጎበኘ ይጠቀላል፣ በክፈያ ጣሪያ ጊዜ ለሁለተኛ ዕድል ይጠብቃል።
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // page:4 ከተጻገ፣ ጠቅላላ ክብደት ከወሰን (1200 > 1024) ይሻግራል፣ ያልተጎበኘ page:2ን ይቅጠላል።
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // ከክብደት ወሰን የሚሻገር መጻግጃ ይገደባል፣ የነገ ግቤቶችን አይቀይርም።
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## መተዋወቂያ መግለጫ

- `WSieve`፦ የካሽ ርዕስ
  - መፈጠር እና ሁኔታ፦ `try_new`፣ `max_entry`፣ `max_weight`፣ `len`፣ `is_empty`፣ `weight`
  - ጥያቄ፦ `get`፣ `get_mut`፣ `peek`፣ `contains`፣ `iter`
  - መጻግጃ እና ማስወገድ፦ `insert`፣ `insert_on_evict`፣ `remove`፣ `evict_one`፣ `trim_to_weight`፣ `trim_to_len`፣ `clear`፣ `shrink_to_fit`
- `InsertOut`፦ የ `insert` መልስ፣ `replaced` እና `evicted_li` ያካትታል
- `Iter`፦ ከአጉልት ወደ አላማከኛ ቅደም-ተከተል ካሽ ውስጥ ያሉ ግቤቶችን የሚገልጽ መዛዋጅ፣ የመጎብኘት ምልክቶችን አይቀይርም
- `Error`፦ የሃሳት ምርጫ (`ZeroLimit`፣ `WeightExceedsMax`፣ `WeightOverflow`፣ `CapacityOverflow`)፣ `Display` እና `core::error::Error` ይሰራል
