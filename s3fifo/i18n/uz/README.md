# s3fifo

Bayt vazni asosida hisoblanadigan skanerlashdan ifloslanishga chidamli S3-FIFO bir oqimli xotira keshi.

S3-FIFO uch navbatli tuzilmasiga asoslanadi (small navbati bir martalik ketma-ket skanerlashni o‘ziga singdiradi, main navbati yuqori chastotali issiq yozuvlarni saqlaydi, ghost navbati small navbatidan chiqarilganlarning qisqacha mazmunini qayd etib, qayta murojaatda to‘g‘ridan-to‘g‘ri yuqori darajaga ko‘tarilishini ta’minlaydi), yozish va chiqarishda umumiy bayt bandligini chegaradan oshirmaslikni qat’iy ta’minlaydi. Ichkarida yagona xesh indeksi, intruziv ikki tomonlama navbat va slotlarni qayta ishlatishdan foydalanib, issiq yo‘llarda kalitlarni klonlash va xeshni qayta-qayta hisoblashdan saqlanadi.

## Foydalanish misoli

```rust
use s3fifo::S3Fifo;

fn main() {
  // 1000 baytlik yuqori chegarali kesh yaratiladi (small navbati taxminan 100 bayt, main navbati taxminan 900 bayt).
  let mut cache = S3Fifo::new(1000);

  // Issiq yozuv yoziladi va get orqali murojaat chastotasi oshiriladi.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek faqat qiymatni o‘qiydi, murojaat chastotasini oshirmaydi.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Bir martalik ketma-ket skanerlash small navbatini to‘ldiradi, main navbatidagi issiq yozuvlarni chiqarmaydi.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Ishlash vaqtida byudjet qisqartirilsa, chegaradan oshgan qism strategiyaga muvofiq darhol chiqariladi.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Yozuvlar faol ravishda o‘chiriladi va kesh tozalanadi.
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

## Interfeys tushuntirishlari

- `S3Fifo::new`: belgilangan maksimal bayt byudjetiga ega kesh instansini yaratadi (quyi chegarasi 1 bayt).
- `max_byte` va `used_byte`: joriy byudjet chegarasi va egallangan baytlar sonini so‘raydi.
- `len` va `is_empty`: joriy mavjud yozuvlar soni va bo‘shlik holatini so‘raydi.
- `set_max_byte`: bayt byudjetini dinamik ravishda o‘zgartiradi va chegaradan oshgan yozuvlarni darhol chiqaradi.
- `get` va `peek`: kesh qiymatini o‘qiydi; `get` chastota hisoblagichini oshiradi, `peek` chiqarish holatini o‘zgartirmaydi.
- `insert`: aniq `weight_byte` bo‘yicha yozuvni yozadi yoki ustidan yozadi; bitta yozuv chegaradan oshsa, eski kalitni o‘chiradi va `false` qaytaradi.
- `remove` va `clear`: belgilangan kalitni olib tashlaydi va bayt hisobini bo‘shatadi, yoki barcha yozuvlar va ghost qaydlarini tozalaydi.

## Bog‘liqliklar

- [ihash](https://crates.io/crates/ihash)
