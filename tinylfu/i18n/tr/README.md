# tinylfu

Sabit bellek kullanılan TinyLFU sıklık kabul filtresi; sayaç-minimum eskizine, kapıcı Bloom filtresine ve periyodik yarıya düşürme tabanına dayanarak son derece düşük bellek maliyetiyle tek tarama trafiğini engeller ve önbellek isabet oranını artırır.

Standart kütüphanesiz ortamlarda çalışmayı destekler; yarıya düşürme tabanı ve sıfırlama [fearless_simd](https://crates.io/crates/fearless_simd) vektör komutlarıyla hızlandırılır, ham anahtar özeti [ihash](https://crates.io/crates/ihash) tarafından sağlanır, tüm süreçte güvensiz kod kullanılmaz.

${ ./bench.md }

## Kullanım Örneği

```rust
use tinylfu::TinyLfu;

fn main() {
  // Filtreyi yaklaşık 1024 aktif öğe kapasitesiyle başlatın.
  let mut filter = TinyLfu::new(1024);

  // Sıcak anahtarları birden fazla kez, soğuk anahtarları tek kez kaydedin.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Tek bir öğenin sıklık tahminini sorgulayın.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Aday sıklık, elenen öğeden kesinlikle yüksek olduğunda kabul edin.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Önceden özetlenmiş anahtarları toplu olarak kaydedin ve sorgulayın.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Vektör komutlarıyla eskizi yarıya düşürün ve kapıcı filtresini temizleyin.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## API Açıklaması

- `TinyLfu::new`: Beklenen sıcak anahtar ölçeğine göre eskiz genişliğini, kapıcı bit genişliğini ve yarıya düşürme eşiğini otomatik olarak türetir.
- `TinyLfu::with_params`: Eskiz genişliğini, kapıcı bit genişliğini ve taban eşiğini açıkça belirtir; değerleri otomatik olarak ikiyin üstel sayısına yuvarlar ve sıfır ya da çok küçük parametreleri güvenle işler; kapıcı bit genişliği sıfırsa kapıcı filtrelemesi atlanır, eşik sıfırsa otomatik yarıya düşürme kapatılır.
- `record_hash`, `record_key`: Tek bir erişimi kaydeder ve doygunluk sonrası mevcut sıklık tahminini döndürür.
- `record_batch`: Önceden özetlenmiş anahtarları toplu olarak kaydeder; taban penceresi tetiklenmemiş aralıklarda iç içe hızlı yoldan geçer.
- `estimate_hash`, `estimate_key`: Tek bir öğenin mevcut sıklık tahminini sorgular.
- `estimate_batch`: İç içe geçme yöntemiyle iki dilimdeki örtüşen önekin sıklık tahminini toplu olarak sorgular.
- `admit_hash`, `admit_key`: Aday sıklık, elenen öğeden kesinlikle yüksekse true döndürür.
- `reset`: Vektör komutlarıyla eskiz sayaçlarını topluca yarıya düşürür, kapıcı filtresini sıfırlar ve örneklem sayacını yarıya düşürür.
- `clear`: Eskizi, kapıcı filtresini ve örneklem sayacını sıfırlar.
- `memory_bytes`: Eskiz ve kapıcı tamponlarının ayırdığı yığın bellek bayt sayısını döndürür.

## Tasarım Noktaları

- Sıklık sayımı dört bitlik doygun sayaçlarla yapılır; üst sınır sabit on beştir, bu da sıcak nokta anahtarlarının uzun vadeli tekelini önler ve çok düşük bellek kullanımını korur.
- Her sekiz baytlık blokta dört sayaç paketlenir; tek sorgu ve güncelleme aynı önbellek satırına düşer, aynı zamanda vektörel yarıya düşürmeyle uyumlu sürekli bayt dizisi sunar.
- Kapıcı filtresi ilk kez görülen anahtarları engeller, tek tarama verisinin ana eskizi kirletmesini önler; yarıya düşürmede eşzamanlı olarak sıfırlanır.
- Varsayılan olarak `std` öz
