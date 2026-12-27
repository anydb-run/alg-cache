# wsieve

SIEVE evict etmə alqoritminə (NSDI 2024) əsaslanan kompakt ikiqat limitli (giriş sayı və ümumi ağırlıq) keş kitabxanası, `no_std` və `alloc` dəstəyi ilə.

İçərisində tək slot massivindən istifadə edərək açarları, dəyərləri, ağırlıqları, giriş qeydlərini və növbə bağlantılarını saxlayır; [hashbrown](https://crates.io/crates/hashbrown)-ın `HashTable<u32>` və [ihash](https://crates.io/crates/ihash)-ın `IHasher` komponentləri ilə slot indeksləməsi əlaqələndirilir. Hər açar yalnız bir nüsxə saxlanır, oxu zamanı uyğun gələn girişdə yalnız `visited` bit qoyulur, zəncir düyünü hərəkət etdirilmir; evict edən kursor `hand` ən köhnə uddan ən yeni uddakən taranır, ziyarət olunmuş girişlər üçün ikinci fürsət təmin edir.

## Performans qiymətləndirməsi

Qiymətləndirmə mühiti Apple M2 Max-dır, `bench` konfiqurasiya faylı (tam əlaqələndirmə zamanı optimallaşdırılmış) istifadə olunur; Zipf paylanması (açar fəzası tutumun 8 qatı, əməliyyat sayı 200 000) şəraitində eyni alt səviyyəli hash cədvəli əsaslı iki istiqamətli zəncirli LRU ilə müqayisə edilir.

- Tutum 4096, ağırlıq limiti 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), uyğun gəlməmə nisbəti 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), uyğun gəlməmə nisbəti 26.88%
  - Çəkmə müddəti nisbəti: 1.00 dəfə, uyğun gəlməmə nisbəti 3.49 faiz punkt azalır
- Tutum 16384, ağırlıq limiti 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), uyğun gəlməmə nisbəti 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), uyğun gəlməmə nisbəti 25.40%
  - Təcil nisbəti: 1.06 dəfə, uyğun gəlməmə nisbəti 0.98 faiz punkt azalır

## Xüsusiyyətlər

- `len() <= max_entry()` və `weight() <= max_weight()` cüt invariantlarını qatı şəkildə təmin edir
- Konstruktor sıfır limitdən və `u32::MAX`-ı aşan giriş limitindən imtina edir; yazma və ya yeniləmə `max_weight`-i aşan ağırlıqlardan imtina edir, uğursuz halda mövcud keş vəziyyətini dəyişmir
- Uyğun gəlmə yolu sıfır zəncir yenidən qurulumu, sıfır əlavə heap ayrılması; borclu açarlarla sorğu dəstəyi
- Callback əsaslı yazma interfeysi `insert_on_evict` təqdim edir; yüksək tezlikli evict etmə yolunda `Vec` ayrılmasından qaçınır
- Sıfır ağırlıqlı girişləri dəstəkləyir, yenə də giriş limiti ilə məhdudlaşır
- Boş slot zənciri vasitəsilə yaddaşın yenidən istifadəsi; `shrink_to_fit` sonuncu boş slotları bərpa edərək indeksləri sıxışdıra bilər
- Tam təhlükəsiz Rust tətbiqi, sıfır `unsafe`

## İstifadə nümunəsi

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1-ə ziyarət olunmuş statusu verilir, evict edən skan zamanı onun üçün ikinci fürsət saxlanılır.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // page:4 əlavə edildikdən sonra ümumi ağırlıq limitdən aşır (1200 > 1024), ziyarət edilməmiş page:2 evict edilir.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Ağırlıq limitini aşan yazma imtina edilir və mövcud girişlər dəyişmir.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## İnterfeys izahı

- `WSieve`: keşin əsas hissəsi
  - Konstruksiya və vəziyyət: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Sorğu: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Yazma və silmə: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: `insert`-in qaytarma nəticəsi, `replaced` və `evicted_li` sahələrini əhatə edir
- `Iter`: yerləşdirilmiş girişləri yeniyyəndən köhnəyə doğru dəstəkləyən iterator, giriş qeydlərini dəyişmir
- `Error`: xəta enumı (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), `Display` və `core::error::Error` təyin edir
