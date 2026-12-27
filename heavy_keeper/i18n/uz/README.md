# heavy_keeper

`no_std` muhiti uchun doimiy xotirada ishlaydigan issiq kalitlar kuzatuvchisi, HeavyKeeper eksponensial soʻnish algoritmini amalga oshiradi.

Barqaror hajmli SoA kovaklar jadvali yordamida sifat belgisi va hisob-kitobni saqlaydi, cheklangan minimal dambir bilan Top-K ni ushlab turadi, sovuq kalitlar esa nol dambir alokatsiyasiga yoziladi.

[fearless_simd](https://crates.io/crates/fearless_simd) orqali ommaviy soʻnish va ommaviy baholashni tezlashtirishni qoʻllab-quvvatlaydi, heš hisob-kitoblari uchun [ihash](https://crates.io/crates/ihash) dan foydalanadi.

${ ./bench.md }

## Xususiyatlar

- Barqaror xotira bandligi: kovaklar jadvali `fp_li` va `count_li` boʻyicha ajratilgan holda saqlanadi, jadval sigʻimi va Top-K uyachalari yaratilish paytida belgilanadi
- Eksponensial soʻnish: kompilyatsiya bosqichida oʻzgaruvchan nuqtali jadval orqali soʻnish ehtimoli hisoblanadi, tizimga deterministik `xorshift64*` soxta tasodifiy manba oʻrnatilgan, ishlayotganda suzuvchi nuqta amallari bajarilmaydi
- Sovuq kalitlar uchun nol alokatsiya: kalit baytlarining nusxasi faqat kalit cheklangan minimal dambirga kiritilganda yoki u yerda almashtirilganda alokatsiya qilinadi
- Portativ vektorlashtirish: `fearless_simd` orqali ommaviy yarim umr soʻnishi va ommaviy chastota baholashni bajaradi, `std` oʻchirilganda avtomatik ravishda skalyar amalga oshirishga qaytadi
- Nol xavfsiz boʻlmagan kod: toʻliq xavfsiz Rust tilida yozilgan, chegaraviy parametrlar avtomatik ravishda cheklanadi va panika yuzaga kelmaydi

## Foydalanish namoyishi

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

  // Barqaror jadval sigʻimi, dambir chegarasi va bitta kalitning baholangan qiymatini chiqaradi
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Oldindan hisoblangan hešlar toʻplamini ommaviy baholaydi
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Issiq kalitlarni hisob-kitob qiymati boʻyicha kamayish tartibida chiqaradi
  println!("top_li        : {:?}", tracker.top_li());

  // Umumiy yarim umrni bajaradi, soʻng maʼlumotlarni tozalab, qayta ishlatadi
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Interfeys tushuntirmasi

- `HeavyKeeper::new(k, width, depth)`: belgilangan Top-K yuqori chegarasi, kovak kengligi va qatorlar soniga ega kuzatuvchini yaratadi; kenglik va qatorlar soni avtomatik ravishda cheklanadi, kenglik ikkining darajasiga yuqoriga yaxlitlanadi
- `HeavyKeeper::with_k(k)`: standart L1 turish konfiguratsiyasidan foydalanib kuzatuvchini yaratadi
- `record(key)`: hešni hisoblab, kalitning bir marta paydo boʻlishini qayd etadi va joriy baholangan chastotani qaytaradi
- `record_with_hash(hash, key)`: oldindan hisoblangan heš yordamida kalitning paydo boʻlishini qayd etadi, minimal dambirga faqat Top-K ga kirishi mumkin boʻlganda murojaat qiladi
- `record_hash(hash)`: faqat kovaklar jadvalidagi hisob-kitoblarni yangilaydi, Top-K dambiriga taʼsir qilmaydi
- `estimate(key)`: kalitning joriy baholangan chastotasini qaytaradi
- `estimate_hash(hash)`: oldindan hisoblangan heš asosida baholangan chastotani qaytaradi
- `estimate_batch(hash_li, out)`: umumiy prefiks doirasidagi heš chastotalarini vektorlashtirilgan holda ommaviy baholaydi
- `decay_all()`: `fearless_simd` yordamida kovak hisob-kitoblari va Top-K hisob-kitoblarini oʻngga bir bit siljitib ikki baravar kamaytiradi, shuningdek nolga tushgan elementlarni olib tashlaydi
- `decay_all_scalar()`: taqqoslash va tekshirish uchun skalyar asosidagi umumiy yarim umr amalga oshirishi
- `top_li()`: baholangan chastota boʻyicha kamayish tartibida joylashtirilgan issiq kalitlar kesmasi va ularning hisob-kitoblarini qaytaradi
- `min_top_count()`: toʻliq minimal dambirdagi eng kichik hisob-kitobni qaytaradi; dambir toʻliq boʻlmasa yoki yuqori chegara nol boʻlsa, nolni qaytaradi
- `clear()`: kovaklar jadvali, Top-K va tasodifiy manba holatini tozalaydi
- `memory_bytes()`: kovaklar jadvali va Top-K uyachalarining barqaror bayt sigʻimini qaytaradi; oldindan ajratilgan issiq kalitlarning oʻzgaruvchan uzunlikdagi bayt mazmunini oʻz ichiga olmaydi
