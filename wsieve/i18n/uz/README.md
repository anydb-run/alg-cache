# wsieve

SIEVE eviksiya algoritmi (NSDI 2024) asosidagi compact ikki chegarali (yozuvlar soni va umumiy og'irlik) kesh kutubxonasi, `no_std` va `alloc` ni qo'llaydi.

Ichki qism yagona slot massivida kalitlarni, qiymatlarni, og'irliklarni, murojaat belgilarini va navbat bog'lanishlarini saqlaydi; slotlarni [hashbrown](https://crates.io/crates/hashbrown) ning `HashTable<u32>` va [ihash](https://crates.io/crates/ihash) ning `IHasher` orqali indekslaydi. Har bir kalit faqat bir marta saqlanadi; o'qish isbotida faqat `visited` belgisi qo'yiladi, zanjir tuguni harakatchanilmaydi. Eviksiya kursori `hand` eng eski tomondan eng yangi tomonga skanerlaydi va oldin murojaat qilingan yozuvlar uchun ikkinchi imkoniyat beradi.

## Ijodiylik baholash

Baholash muhiti Apple M2 Max, `bench` konfiguratsiya fayli (to'liq bog'lashda optimallashtirilgan) ishlatiladi; Zipf taqsimoti (kalitlar maydoni sig'imga sakkiz baravar, operatsiyalar soni ikki yuz ming) asosida bir xil pastki hash jadvaliga ega ikki tomonlama zanjirli LRU bilan solishtirildi.

- Sig'im 4096, og'irlik yuqori chegarasi 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), to'g'ri tushmaslik darajasi 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), to'g'ri tushmaslik darajasi 26.88%
  - Vaqt nisbati: 1.00 barobar, to'g'ri tushmaslik darajasi 3.49 foiz nuqtaga kamaydi
- Sig'im 16384, og'irlik yuqori chegarasi 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), to'g'ri tushmaslik darajasi 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), to'g'ri tushmaslik darajasi 25.40%
  - Tezlanish koeffitsienti: 1.06 barobar, to'g'ri tushmaslik darajasi 0.98 foiz nuqtaga kamaydi

## Xususiyatlar

- `len() <= max_entry()` va `weight() <= max_weight()` qo'shma invariantlari qat'iy saqlanadi
- Konstruksiya nol chegarani va `u32::MAX` dan oshgan yozuvlar yuqori chegarasini rad etadi; yozish yoki yangilash `max_weight` dan oshgan og'irlikni rad etadi, xatolikda mavjud kesh holati o'zgarmaydi
- Isbot yo'lidagi zanjir qayta tartiblanishi yo'q, qo'shimcha to'rtikatta taqsimot yo'q; ijaradagi kalit orqali so'rov qo'llab-quvvatlanadi
- `insert_on_evict` qaytib chaqiruv yozish interfeysi taqdim etiladi; yuqori tezlikdagi eviksiya yo'lida `Vec` taqsimotidan qochish mumkin
- Nol og'irlikdagi yozuvlar qo'llab-quvvatlanadi, lekin yozuvlar soni yuqori chegarasi bilan cheklangan
- Bo'sh slotlar zanjiri orqali xotira qayta ishlatiladi; `shrink_to_fit` orqa bo'sh slotlarni qaytarib olib, indeksni siqish mumkin
- To'liq xavfsiz Rust implementatsiyasi, `unsafe` dan foydalanilmagan

## Foydalanish namoyishi

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1 ni tashrif buyurilgan deb belgilaydi; eviksiya skanerida uning uchun ikkinchi imkoniyat saqlanadi.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // page:4 qo'shilgandan keyin umumiy og'irlik chegaradan oshadi (1200 > 1024), tashrif buyurilmagan page:2 eviktsiya qilinadi.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Og'irlik yuqori chegarasidan oshgan yozish rad etiladi va mavjud yozuvlar o'zgarmaydi.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Interfeys tavsifi

- `WSieve`: keshning asosiy qismi
  - Konstruksiya va holat: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - So'rovlar: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Yozish va o'chirish: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: `insert` ning qaytish natijasi; `replaced` va `evicted_li` ni o'z ichiga oladi
- `Iter`: yashayotgan yozuvlarni yangidan eskiga ko'ra bosib o'tadigan iterator; murojaat belgilarini o'zgartirmaydi
- `Error`: xato enumi (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`); `Display` va `core::error::Error` ni amalga oshiradi
