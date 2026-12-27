# heavy_keeper

`no_std` ortamlarına yönelik, bellekte daimî olarak bulunan sıcak anahtar izleyicisi; HeavyKeeper üssel sönümlendirme algoritmasını uygular.

Sabit boyutlu SoA kova tablosunda parmak izlerini ve sayımları saklar; sınırlı bir minimum yığınla Top-K'yı korur; soğuk anahtarların yazımında sıfır yığın tahsisi yapar.

[fearless_simd](https://crates.io/crates/fearless_simd) aracılığıyla toplu sönümlendirme ve toplu tahmini hızlandırmayı destekler; karma hesaplamasında [ihash](https://crates.io/crates/ihash) kullanır.

${ ./bench.md }

## Özellikler

- Sabit bellek kullanımı: Kova tablosu `fp_li` ve `count_li` olarak ayrı saklanır; tablo kapasitesi ve Top-K yuvaları oluşturma sırasında belirlenir
- Üssel sönümlendirme: Sönümlendirme olasılığı derleme zamanında sabit noktalı tablo aramasıyla hesaplanır; deterministik bir `xorshift64*` sözde rastgele kaynağı yerleşiktir; çalışma zamanında kayan nokta işlemi yoktur
- Soğuk anahtarlarda sıfır tahsis: Anahtar bayt kopyası yalnızca anahtar sınırlı minimum yığına girdiğinde veya oradaki bir girdiyi değiştirdiğinde tahsis edilir
- Taşınabilir vektörleştirme: `fearless_simd` aracılığıyla toplu yarı ömür sönümlendirmesi ve toplu frekans tahmini gerçekleştirilir; `std` devre dışı bırakıldığında otomatik olarak skaler uygulamaya geri dönülür
- Sıfır güvensiz kod: Tamamen güvenli Rust ile yazılmıştır; anormal sınır parametreleri otomatik olarak kıstırılır ve panik tetiklenmez

## Kullanım Örneği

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

  // Sabit tablo kapasitesini, yığın eşiğini ve tek anahtar tahmin değerini yazdırır
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Önceden hesaplanmış bir karma grubunu toplu olarak tahmin eder
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Sıcak anahtarları sayım değerine göre azalan sırada yazdırır
  println!("top_li        : {:?}", tracker.top_li());

  // Tamamına yarı ömür uygular, temizler ve yeniden kullanır
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Arayüz Açıklaması

- `HeavyKeeper::new(k, width, depth)`: Belirtilen Top-K üst sınırı, kova genişliği ve satır sayısına sahip izleyiciyi oluşturur; genişlik ve satır sayısı otomatik olarak kıstırılır, genişlik iki kuvvetine yukarı yuvarlanır
- `HeavyKeeper::with_k(k)`: Varsayılan L1 kalıcı yapılandırmasını kullanarak izleyici oluşturur
- `record(key)`: Karmayı hesaplar ve bir anahtar görünümünü kaydeder, mevcut tahmin edilen frekansı döndürür
- `record_with_hash(hash, key)`: Önceden hesaplanmış karmayı kullanarak anahtar görünümünü kaydeder; minimum yığına yalnızca Top-K'ya girme olasılığı olduğunda erişir
- `record_hash(hash)`: Yalnızca kova tablosu sayımını günceller, Top-K yığınına dokunmaz
- `estimate(key)`: Anahtarın mevcut tahmin edilen frekansını döndürür
- `estimate_hash(hash)`: Önceden hesaplanmış karmaya göre tahmin edilen frekansı döndürür
- `estimate_batch(hash_li, out)`: Ortak önek aralığındaki karma frekanslarını vektörleştirilmiş toplu tahminle hesaplar
- `decay_all()`: `fearless_simd` kullanarak kova sayımlarını ve Top-K sayımlarını topluca sağa kaydırarak yarıya indirir ve sıfıra düşen girdileri kaldırır
- `decay_all_scalar()`: Karşılaştırmalı doğrulama için skaler referans uygulamasıyla genel yarı ömür sönümlendirmesi
- `top_li()`: Tahmin edilen frekansa göre azalan sırada sıralanmış sıcak anahtar dilimini ve sayımlarını döndürür
- `min_top_count()`: Dolu minimum yığının en küçük sayımını döndürür; yığın dolu değilse veya üst sınır sıfırsa sıfır döndürür
- `clear()`: Kova tablosunu, Top-K'yı ve rastgele kaynak durumunu temizler
- `memory_bytes()`: Kova tablosu ve Top-K yuvalarının sabit bayt kapasitesini döndürür; ayrılmış sıcak anahtarların değişken uzunluktaki bayt içeriğini içermez
