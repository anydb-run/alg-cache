# wsieve

SIEVE atıma algoritmasına (NSDI 2024) dayalı, çift sınırlı (girdi sayısı ve toplam ağırlık) kompakt önbellek kütüphanesi; `no_std` ve `alloc` destekler.

İçeride tek bir yuva dizisi; anahtar, değer, ağırlık, erişim işareti ve kuyruk bağlantısı için kullanılır. [hashbrown](https://crates.io/crates/hashbrown) kütüphanesinin `HashTable<u32>` tipi ile [ihash](https://crates.io/crates/ihash) kütüphanesinin `IHasher` tipi yuvaları endeksler. Her anahtar yalnızca bir kez saklanır; okuma isabetinde yalnızca `visited` işareti konur, bağlantılı liste düğümü taşınmaz. Atıma imleci `hand` en eski uçtan en yeni uca doğru tarama yaparak erişilmiş girdilere ikinci bir şans tanır.

## Performans Değerlendirmesi

Değerlendirme ortamı Apple M2 Max'tir; `bench` yapılandırma profili (tam bağlamada optimizasyon açık) kullanılarak Zipf dağılımında (anahtar uzayı kapasitenin sekiz katı, operasyon sayısı iki yüz bin) aynı temel hash tablosuna sahip çift yönlü bağlantılı liste LRU ile karşılaştırma yapılır.

- Kapasite 4096, ağırlık sınırı 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), isabet etmeme oranı %23.39
  - LRU: 11.84 ns/op (84.44 Mops/s), isabet etmeme oranı %26.88
  - Süre oranı: 1.00 kat, isabet etmeme oranı 3.49 yüzde puan azaldı
- Kapasite 16384, ağırlık sınırı 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), isabet etmeme oranı %24.42
  - LRU: 12.36 ns/op (80.90 Mops/s), isabet etmeme oranı %25.40
  - Hızlanma oranı: 1.06 kat, isabet etmeme oranı 0.98 yüzde puan azaldı

## Özellikler

- `len() <= max_entry()` ve `weight() <= max_weight()` çift değişmezinin katı şekilde korunması
- Oluşturma sıfır sınırı ve `u32::MAX`'i aşan girdi sınırı reddedilir; yazma veya güncelleme `max_weight`'i aşan ağırlığı reddeder, başarısızlıkta mevcut önbellek durumu değiştirilmez
- Isabet yolunda sıfır bağlantılı liste yeniden dizilimi, sıfır ek yığın ayırma; anahtar referansıyla sorgulama desteklenir
- `insert_on_evict` geri çağrılı yazma arayüzü; yüksek frekanslı atıma yolunda `Vec` ayırmasını önler
- Sıfır ağırlıklı girdiler desteklenir, yine de girdi sınırı uygulanır
- Boş yuvaların bağlantılı listeyle yeniden kullanımı; `shrink_to_fit` sonundaki boş yuvaları geri alır ve endeksi sıkıştırır
- Saf güvenli Rust uygulaması, sıfır `unsafe`

## Kullanım Demosu

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1'i ziyaret edildi olarak işaretler; atama taramasında ona ikinci bir şans tanır.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // page:4 eklendikten sonra toplam ağırlık üst sınırı aşıldı (1200 > 1024), ziyaret edilmemiş page:2 atıldı.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Ağırlık üst sınırını aşan yazma işlemleri reddedilir ve mevcut girişler değiştirilmez.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Arayüz Açıklaması

- `WSieve`: Önbellek gövdesi
  - Oluşturma ve durum: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Sorgulama: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Yazma ve silme: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: `insert` işleminin dönüş sonucu; `replaced` ve `evicted_li` alanlarını içerir
- `Iter`: Rezident girişleri en yenisinden en eskisine doğru dolaşan iteratör; ziyaret işaretlerini değiştirmez
- `Error`: Hata sayacı (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`); `Display` ve `core::error::Error` uygular
