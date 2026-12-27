# tinylfu

በቋሚ ማህደረ ትውስታ የሚሰራ TinyLFU ድግግሞሽ መግቢያ ፊልተር፣ በCount-Min Sketch፣ በGatekeeper Bloom Filter እና በየጊዜው በሚከናወን ሁለት እጥፍ መቀነስ ላይ የተመሠረተ፤ በእጅጉ ዝቅተኛ የማህደረ ትውስታ ወጪ ከአንድ ጊዜ የሚያልፍ ትራፊክን በመከላከል የካሸ ማግኘት መጠንን ያሻሽላል።

ያለ መደበኛ ላይብራሪ አካባቢ መሥራትን ይደግፋል፤ ሁለት እጥፍ መቀነስና ማጥራት [fearless_simd](https://crates.io/crates/fearless_simd) የቬክተር ትእዛዞችን በመጠቀም ይፋጠናሉ፣ የመጀመሪያ ቁልፍ ሃሽን [ihash](https://crates.io/crates/ihash) ይሰጣል፤ ሂደቱ ሙሉ በሙሉ ያለ አደገኛ ኮድ ነው።

${ ./bench.md }

## የአጠቃቀም ምሳሌ

```rust
use tinylfu::TinyLfu;

fn main() {
  // ለ1024 ገደማ ንቁ ዝርዝሮች ፊልተሩን ይጀምሩ።
  let mut filter = TinyLfu::new(1024);

  // ሞቃት ቁልፎችን በተደጋጋሚ፣ ቀዝቃዛ ቁልፎችን ደግሞ አንድ ጊዜ ዝርዝር ያድርጉ።
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // የአንድን ዝርዝር ድግግሞሽ ግምት ይጠይቁ።
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // የሚመከረው ድግግሞሽ ከሚያስወገዱት ዝርዝር በግልጽ ከፍተኛ ሲሆን ብቻ መግቢያ ይፈቀዳል።
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // ቅድመ-ሃሽ የተደረጉ ቁልፎችን በቡድን ዝርዝር ያድርጉና በቡድን ይጠይቁ።
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // በቬክተር ትእዛዞች Sketch-ን በሁለት ይከፋፍሉ እና Gatekeeper Filter-ን ያጽዳዩ።
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## የመገናኛ ገጽታ መግለጫ

- `TinyLfu::new`፦ በሚጠበቅ የሞቃት ቁልፎች መጠን ላይ ተመርካህ የSketch ስፋት፣ የGatekeeper ቢት ስፋት እና የሁለት እጥፍ መቀነስ ደረጃ በራሱ ይወስናል።
- `TinyLfu::with_params`፦ የSketch ስፋት፣ የGatekeeper ቢት ስፋት እና የመቀነስ ደረጃ በግልጽ ይወስናል፤ እነዚህን ወደ ቀጣዩ የሁለት ኃይል ወደ ላይ ያዞርና ዜሮ ወይም እጅግ ትንሽ መጠኖችን በአላፊነት ይቆጣጠራል፤ የGatekeeper ቢት ስፋት ዜሮ ሲሆን የGatekeeper ፊልተሩን ያሳልፋል፣ ደረጃው ዜሮ ሲሆን ደግሞ የራስ-ሰር ሁለት እጥፍ መቀነስን ይዘጋል።
- `record_hash`፣ `record_key`፦ አንድን ጊዜ የተደረገ ግብይት ዝርዝር ያድርጉ እና ከተጠጋ በኋላ ያለውን የአሁኑን ድግግሞሽ ግምት ይመልሳሉ።
- `record_batch`፦ ቅድመ-ሃሽ የተደረጉ ቁልፎችን በቡድን ዝርዝር ያድርጉ፤ የመቀነስ መስኬቱ ሳይነሳ በሚገኙት ክፍተቶች ውስጥ የተለዋዋጭ ፈጣን መንገድን ይከተላል።
- `estimate_hash`፣ `estimate_key`፦ የአንድን ዝርዝር የአሁኑን ድግግሞሽ ግምት ይጠይቁ።
- `estimate_batch`፦ ሁለት ቅደም ተከተሎች የሚደራረቡበትን ቀዳሚ ክፍል በተለዋዋጭ መንገድ በቡድን ይጠይቁ።
- `admit_hash`፣ `admit_key`፦ የሚመከረው ድግግሞሽ ከሚያስወገዱት ዝርዝር በግልጽ ከፍተኛ ከሆነ እውነት ይመልሳሉ።
- `reset`፦ በቬክተር ትእዛዞች የSketch ቆጣሪዎችን በአንድነት በሁለት ይከፋፍሉ፣ የGatekeeper ፊልተርን ይጽዱ እና የናሙና ቆጣሪንም በሁለት ይከፋፍሉ።
- `clear`፦ Sketch-ን፣ የGatekeeper ፊልተርን እና የናሙና ቆጣሪን ይጽዱ።
- `memory_bytes`፦ Sketch-ና Gatekeeper ቡፈር በሄፕ ላይ የሚይዙትን የባይት ብዛት ይመልሳል።

## የንድፍ ዋና ነጥቦች

- የድግግሞሽ ቆጣሪዎች አራት ቢት የሚጠጉ ቆጣሪዎችን ይጠቀማሉ፤ ከፍተኛው ወሰን አስራ አምስት ሆኖ የተወሰነ ሲሆን፣ ይህም ሞቃት ቁልፎች ለረጅም ጊዜ ቦታውን ሁሉ እንዳይቆጣጠሩና እጅግ ትንሽ የማህደረ ትውስታ እንዲጠቀሙ ያደርጋል።
- በእያንዳንዱ ስምንት ባይት ብሎክ ውስጥ አራት የቆጣሪ መስመሮች ይጠቅላላሉ፤ አንድ ጊዜ የሚደረግ ጥያቄና ማዘመን በአንድ የካሸ መስመር ውስጥ ይወዳደራሉ፣ በውጭም ለሁለት እጥፍ ቬክተር ሂደት የሚሆን ቀጣይ የባይት ሰንጠረዥ ያቀርባሉ።
- Gatekeeper Filter ለመጀመሪያ ጊዜ የታዩ ቁልፎችን ይከላከላል፤ ይህም በአንድ ጊዜ የሚያልፍ መረጃ ዋናውን Sketch እንዳይበክል ይከላከላል፣ በሁለት እጥፍ ሲደረግም በተመሳሳይ ጊዜ ይጠራረጋል።
- `std` ባህሪው በነባሪ ለመጠቀም የተቀረጸ ሲሆን፣ የቬክተር ትእዛዝ ስብስቡን በዳይናሚክ ለመለየት ይረዳል፤ የነባሪውን ባህሪ ከዘጋ በኋላ ሙሉ በሙሉ ደህና የሆነ ስካላር መንገድ ወደ መመለስ ይሄዳል፣ በዚህም የመደበኛ ላይብራሪ ያልባ አካባቢዎችን ሙሉ በሙሉ ይደግፋል።
