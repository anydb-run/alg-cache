# s3fifo

Bayt ağırlığına göre ücretlendirilen, tarama kirlenmesine karşı dirençli S3-FIFO tek iş parçacıklı bellek önbelleği.

S3-FIFO'nun üç kuyruklu yapısına (small kuyruğu tek seferlik sıralı taramaları emer, main kuyruğu yüksek frekanslı popüler öğeleri korur, ghost kuyruğu small kuyruğundan atılan özetleri kaydederek yeniden erişimde doğrudan yükseltme sağlar) dayalı olarak, yazma ve atma işlemlerinde toplam bayt kullanımının sınırı aşmaması sıkı biçimde korunur. Dahili olarak tek aşamalı karma dizinleme, müdahaleci çift yönlü kuyruk ve yuva yeniden kullanımı uygulanarak popüler yollardaki anahtar kopyalama ve tekrar eden karma hesaplama işlemlerinden kaçınılır.

## Kullanım örneği

```rust
use s3fifo::S3Fifo;

fn main() {
  // 1000 bayt üst sınırlı bir önbellek oluşturulur (small kuyruğu yaklaşık 100 bayt, main kuyruğu yaklaşık 900 bayt).
  let mut cache = S3Fifo::new(1000);

  // Popüler öğeler yazılır ve get ile erişim sıklığı artırılır.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek yalnızca değeri okur, erişim sıklığını artırmaz.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Tek seferlik sıralı tarama small kuyruğunu doldurur, main kuyruğundaki popüler öğeleri atmaz.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Çalışma zamanında bütçe küçültülürse, aşan kısım politika gereği derhal atılır.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Öğeler aktif olarak silinir ve önbellek temizlenir.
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

## Arayüz açıklamaları

- `S3Fifo::new`: Belirtilen maksimum bayt bütçesine sahip bir önbellek örneği oluşturur (alt sınır 1 bayttır).
- `max_byte` ve `used_byte`: Mevcut bütçe üst sınırını ve kullanılan bayt sayısını sorgular.
- `len` ve `is_empty`: Mevcut aktif öğe sayısını ve boş olup olmadığını sorgular.
- `set_max_byte`: Bayt bütçesini dinamik olarak ayarlar ve aşan öğeleri derhal atar.
- `get` ve `peek`: Önbellek değerini okur; `get` sıklık sayacını artırır, `peek` atma durumunu değiştirmez.
- `insert`: Belirtilen `weight_byte` değerine göre bir öğeyi yazar veya üzerine yazar; tek bir öğe sınırı aşarsa eski anahtarı siler ve `false` döndürür.
- `remove` ve `clear`: Belirtilen anahtarı kaldırıp bayt sayacını serbest bırakır veya tüm öğeleri ve ghost kayıtlarını temizler.

## Bağımlılıklar

- [ihash](https://crates.io/crates/ihash)
