# size_lru

Oʻzgaruvchan uzunlikdagi obyektlarni bayt byudjeti boʻyicha keshlaydi. LHD soʻnggi kirish oraligʻi va hit tarixiga asoslanib, har bir baytga toʻgʻri keladigan kutilgan hitlar soni pastroq boʻlgan yozuvlarni birinchi navbatda chiqarib tashlaydi.

Obyekt saqlash xizmati undan metamaʼlumotlar yoki faol boʻlaklarni keshlash uchun foydalanishi mumkin. Kesh kaliti obyekt versiyasi va boʻlak joylashuvini oʻz ichiga olishi kerak, shunda ustiga yozgandan keyin eski mazmun oʻqilmasin.

## Foydalanish

Toʻliq ishlaydigan kod [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs) da keltirilgan.

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Chiqarib tashlashdan oldin olib tashlanadigan qiymatni oʻqish mumkin
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("chiqarib tashlash key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // Chiqarib tashlashni ishga tushirish uchun yana bitta yozuv yozing
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Hajm parametrlari

`set` ning `size` qiymati qiymatning oʻzi egallagan baytlar sonini bildiradi. Kesh har bir yozuv uchun avtomatik ravishda `ENTRY_OVERHEAD` (96 bayt) doimiy qoʻshimcha xarajatini qoʻshadi va uni byudjetga kiritadi.

Bitta yozuv qoʻshimcha xarajat bilan birga byudjetdan oshsa, yozilmaydi. Agar bu kalit allaqachon mavjud boʻlsa, eski yozuv olib tashlanadi va callback ishga tushiriladi.

Byudjet faqat yozuvlarning hisobga olingan umumiy hajmini cheklaydi. Konteynerning zaxiralangan joyi, statistika jadvallari va eʼlon qilinmagan heap ajratmalari haqiqiy xotira sarfiga taʼsir qiladi. Katta obyektlarni keshlashda boʻlaklar boʻyicha hisob-kitob qilish mumkin, bu `u32` oraligʻidan oshadigan uzunliklarni kesib tashlashning oldini oladi.

## Chiqarib tashlash callbacki

`OnRm` oʻchirish yoki chiqarib tashlashdan oldin ishga tushadi; u orqali `cache.peek(key)` yordamida olib tashlanadigan qiymatni oʻqish mumkin. Callback faqat keshning faqat oʻqish uchun moʻljallangan havolasini oladi va kesh holatini oʻzgartira olmaydi. Sigʻadigan ustiga yozish callbackni ishga tushirmaydi.

Callback kerak boʻlmaganda `Lhd::new(max)` dan foydalaniladi; standart callback `NoOnRm` hech qanday qoʻshimcha harakat qilmaydi.

## Interfeys

- `Lhd::new(max)`：belgilangan bayt byudjetiga ega kesh yaratadi.
- `Lhd::with_on_rm(max, on_rm)`：oʻchirish callbackiga ega kesh yaratadi.
- `get(&mut self, key)`：qiymatni oʻqiydi va hit statistikasini yangilaydi.
- `peek(&self, key)`：qiymatni oʻqiydi, hit statistikasini yangilamaydi.
- `set(&mut self, key, val, size)`: yozuvni yozish yoki yangilash, byudjetdan oshganda chiqarib tashlash.
- `rm(&mut self, key)`: kalit bo'yicha o'chirish.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: bayt byudjetini ko'rish yoki dinamik sozlash (hajmni qisqartirishda darhol LHD bo'yicha chiqarib tashlash va `OnRm` ni ishga tushirish), yozuvlar soni va bo'shligini ko'rish.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: platformalararo bo'sh xotira namunalarini olish (Linux cgroup v2 va `/proc/meminfo` ni birlashtiradi, macOS `host_statistics64` ni o'qiydi) hamda quyi va yuqori chegaralar bilan cheklash, bo'laklar bo'yicha teng taqsimlash va gisterezis orqali tebranishni oldini olishga ega adaptiv sig'im kontrolleri.
- `SizeLru`: umumiy kesh interfeysi, `Lhd` va `NoCache` ikkalasi ham amalga oshirilgan.
- `NoCache`: bo'sh operatsiyali kesh, generik kodda keshni o'chirish yoki asosiy chiziq sifatida foydalanish mumkin.
- `ENTRY_OVERHEAD`: har bir yozuvning doimiy xarajat konstantasi.

## Dizayn

- Issiq metadata va sovuq yuklama ajratilgan. Namuna olish asosidagi chiqarib tashlashda faqat har biri 16 baytlik metadata massivi skanerlanadi, bu kesh qatori misslarini kamaytiradi.
- Indeks 32 bitli xeshni va 32 bitli slotni bitta `u64` ga joylashtiradi, kalitlar faqat yuklamada saqlanadi, takroriy klonlashdan qochiladi. Chiziqli zondlash orqaga siljitish orqali o'chirish bilan birgalikda ishlaydi, tombstone'lar to'planmaydi.
- foydali yuk saqlash kalitining xesh qiymati; evict qilish va oxirgi yozuvlarni ko‘chirishda obyekt yo‘lini qayta skanerlash shart emas.
- Sovuq ishga tushirishda faqat o‘qish uchun mo‘ljallangan zichlik jadvali umumiy ishlatiladi. Har bir yosh toifasi uchun hit, evict va zichlik massivlari talab bo‘yicha ajratiladi. Davriy pasaytirish faqat yoqilgan toifalarni qayta ishlaydi.
- Kichik kesh nomzodlarni aylanib chiqadi, katta kesh tasodifiy tanlab oladi, ko‘pi bilan 256 ta yozuvni taqqoslaydi. Nol zichlikka duch kelinganda to‘xtash mumkin. Mavjud yozuvni kengaytirishda avval uni nomzodlar to‘plamidan chiqarib tashlang, darhol evict qilinishining oldini olish uchun.

## Murakkablik

Xesh taqsimoti bir xil va kalit uzunligi qat’iy bo‘lganda, qidirish va o‘chirishning kutilayotgan vaqti O(1). Bir marta yozishda e ta yozuv evict qilinadi, kutilayotgan amortizatsiyalangan vaqt O(1 + e). Uzun kalitlar uchun xeshlash va taqqoslash xarajatlari ham hisobga olinadi; callbacklar, destruktorlar va davriy statistika yangilanishlari ham bitta kechikishga ta’sir qiladi.

Uzluksiz massivlar va indekslar egallagan joy tarixiy eng yuqori yozuvlar soniga proporsional, o'chirilgandan keyin sig'im saqlanadi. Har bir statistika massivi 16 KiB egallaydi, barchasi yoqilganda har bir nusxa uchun jami 672 KiB.

Namuna olish uchun [fastrand](https://crates.io/crates/fastrand) ga, xesh hisoblash uchun [ihash](https://crates.io/crates/ihash) ga bog'liq.

## Fon

1966-yilda László Bélády optimal kesh chiqarish strategiyasi MIN/OPT ni taklif qildi: kelajakda eng oxirida murojaat qilinadigan yozuvni chiqarib tashlash. Bu strategiya kelajakdagi soʻrovlarni oldindan bilishni talab qiladi va toʻgʻridan-toʻgʻri amalga oshirib boʻlmaydi.

2018-yilda Nathan Beckmann va boshqalar NSDI da [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) maqolasini chop etishdi, unda keshdan chiqarish qatʼiy xotira hajmida hitlar sonini maksimallashtirish optimallashtirish masalasi sifatida modellashtiriladi: tarixiy murojaatlar asosida kutilayotgan hitlar soni baholanadi, soʻngra u yozuv oʻlchamiga boʻlinib hit zichligi aniqlanadi va shu asosda chiqarib tashlanadigan obyekt tanlanadi.
