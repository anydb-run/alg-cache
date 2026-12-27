# tinylfu

Konstanta xotirali TinyLFU chastota kirish filtri: hisoblash minimal eskizi, vosatchi Bloom filtri va davriy yarmiga kamaytirish asosida; juda kam xotira sarfi bilan bir martalik skanerlash oqimini to‘‘sib, keshga tushish ko‘‘rsatkichini oshiradi.

Standart kutubxonasiz muhitda ishlashni qo‘‘llab-quvvatlaydi; yarmiga kamaytirish va nolga qaytarish [fearless_simd](https://crates.io/crates/fearless_simd) vektorli instruktsiyalari orqali tezlashtiriladi, asosiy kalit gashlashi [ihash](https://crates.io/crates/ihash) tomonidan ta‘minlanadi, butun jarayonda xavfsiz bo‘‘lmagan kod mavjud emas.

${ ./bench.md }

## Ishlatish namoyishi

```rust
use tinylfu::TinyLfu;

fn main() {
  // Taxminan 1024 ta faol elementga mos ravishda filtrni dasturlash.
  let mut filter = TinyLfu::new(1024);

  // Issiq kalitlarni bir necha marta, sovuq kalitlarni bir marta qayd etish.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Bir element chastota bahosini so‘‘rash.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Faqat nomzod chastota chetlatilgan elementnikidan qat‘iy yuqori bo‘‘lganda kirishga ruxsat berish.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Oldindan gashlangan kalitlarni ommaviy qayd etish va ommaviy so‘‘rash.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Vektorli instruktsiyalar orqali eskizni yarmiga kamaytirish va vosatchi filtrini tozalash.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Interfeys tushuntirishlari

- `TinyLfu::new`: kutilayotgan issiq kalitlar miqdoriga qarab eskiz kengligi, vosatchi bit kengligi va yarmiga kamaytirish chegarasini avtomatik hisoblaydi.
- `TinyLfu::with_params`: eskiz kengligi, vosatchi bit kengligi va kamaytirish chegarasini aniq belgilaydi; qiymatlar avtomatik ravishda ikkining darajasiga yuqoriga yaxlitlanadi, nol yoki juda kichik parametrlar xavfsiz ishlov beriladi; vosatchi bit kengligi nol bo‘‘lsa vosatchi filtri o‘‘tkazib yuboriladi, chegarasi nol bo‘‘lsa avtomatik yarmiga kamaytirish o‘‘chiriladi.
- `record_hash`, `record_key`: bir martalik kirishni qayd etadi va to‘‘yingan holatdagi joriy chastota bahosini qaytaradi.
- `record_batch`: oldindan gashlangan kalitlarni ommaviy qayd etadi; kamaytirish oynasi faollashmagan oraliqlarda o‘‘zaro almashinuvli tezkor yo‘‘ldan foydalanadi.
- `estimate_hash`, `estimate_key`: bir elementning joriy chastota bahosini so‘‘rash.
- `estimate_batch`: ikkita kesimning ustma-ust tushadigan prefiksini o‘‘zaro almashinuvli usulda ommaviy so‘‘rash.
- `admit_hash`, `admit_key`: nomzod chastota chetlatilgan elementnikidan qat‘iy yuqori bo‘‘lganda haqiqiy qiymatni qaytaradi.
- `reset`: vektorli instruktsiyalar yordamida eskiz hisoblagichlarini yarmiga kamaytiradi, vosatchi filtrini nolga qaytaradi va namuna hisobini yarmiga kamaytiradi.
- `clear`: eskiz, vosatchi filtri va namuna hisobini nolga qaytaradi.
- `memory_bytes`: eskiz va vosatchi buferlari egallaydigan dastgoh xotirasining baytlar sonini qaytaradi.

## Loyiha asoslari

- Chastota hisoblash to‘‘rt bitli to‘‘yingan hisoblagichlardan foydalanadi; yuqori chegarasi o‘‘n beshga belgilanadi, bu issiq kalitlarning uzoq vaqt davomida monopol bo‘‘lib qolishiga yo‘‘l qo‘‘ymaydi va juda kichik xotira sarfini saqlaydi.
- Har bir sakkiz baytlik blokka to‘‘rt qator hisoblagich joylashtiriladi; bir so‘‘rov va yangilash bir kesh qatoriga tushadi, shu bilan birga tashqi ko‘‘rinishda uzluksiz baytlar massivini taqdim etib vektorli yarmiga kamaytirish bilan ishlashni ta‘minlaydi.
- Gatekeeper filtri birinchi marta uchraydigan kalitlarni to'sib oladi, bir martalik skanerlash ma'lumotlarining asosiy eskizni ifloslashini oldini oladi, yarimlashganda sinxron ravishda nolga qaytaradi.
- Standart ravishda `std` xususiyati yoqiladi, vektor buyruklar to'plamini dinamik aniqlash uchun; standart xususiyatlar o'chirilgach to'liq xavfsiz sklyar yo'liga qaytadi va standart kutubxonasiz muhitga to'liq mos.
