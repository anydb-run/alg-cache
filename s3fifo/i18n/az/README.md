# s3fifo

Bayt çəkisinə görə ödəniş edilən, skanlama çirklənməsinə qarşı S3-FIFO tək iştəkli yaddaş keşişi.

S3-FIFO üç növbəli struktura əsaslanır (small növbəsi bir dəfəlik ardıcıl skanlamaları qəbul edir, main növbəsi yüksək tezlikli populyar elementləri saxlayır, ghost növbəsi small növbəsindən çıxarılan elementlərin xülasələrini qeyd edərək təkrar girişlərdə birbaşa yüksəldilməni təmin edir); yazma və çıxarma zamanı ümumi bayt tutumunun limitdən keçməməsi ciddi qorunur. Daxildə tək dəfəlik hash indeksi, müdaxiləli ikitərəfli növbə və yuvaların təkrar istifadəsi tətbiq olunaraq populyar yollardakı açar klonlaşdırması və təkrar hash hesablamaları aradan qaldırılır.

## İstifadə nümunəsi

```rust
use s3fifo::S3Fifo;

fn main() {
  // 1000 bayt limitli keş yaradın (small növbəsi təxminən 100 bayt, main növbəsi təxminən 900 bayt).
  let mut cache = S3Fifo::new(1000);

  // Populyar elementləri yazın və get vasitəsilə giriş tezliyini artırın.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek yalnız dəyəri oxuyur, giriş tezliyini artırmır.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Bir dəfəlik ardıcıl skanlama small növbəsini doldurur, main növbəsindəki populyar elementləri çıxarmır.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // İş zamanı büdcəni azaltmaq olar; artıq hissə dərhal strategiyaya uyğun çıxarılır.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Elementləri aktiv silin və keşi boşaldın.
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

## Arayüz izahı

- `S3Fifo::new`: Müəyyən edilmiş maksimum bayt büdcəsinə malik keş nümunəsi yaradır (aşağı limit 1 baytdır).
- `max_byte` və `used_byte`: Cari büdcə limitini və tutulan bayt sayını sorğulayır.
- `len` və `is_empty`: Cari mövcud element sayını və boş olub-olmadığını sorğulayır.
- `set_max_byte`: Bayt büdcəsini dinamik tənzimləyir və artıq elementləri dərhal çıxarır.
- `get` və `peek`: Keşdəki dəyəri oxuyur; `get` tezlik sayını artırır, `peek` isə çıxarma vəziyyətini dəyişmir.
- `insert`: Açıq göstərilən `weight_byte` əsasında element yazır və ya əvəz edir; bir element limiti aşdıqda köhnə açarı silir və `false` qaytarır.
- `remove` və `clear`: Müəyyən açarı silərək bayt sayını azaldır və ya bütün elementləri, eləcə də ghost qeydlərini silir.

## Asılılıqlar

- [ihash](https://crates.io/crates/ihash)
