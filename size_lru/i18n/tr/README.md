# size_lru

Değişken uzunluktaki nesneleri bayt bütçesine göre önbelleğe alır. LHD, son erişim aralıklarına ve geçmiş isabet durumlarına dayanarak bayt başına beklenen isabet sayısı daha düşük olan girdileri öncelikli olarak temizler.

Nesne depolama, meta verileri veya popüler parçaları önbelleğe almak için bunu kullanabilir. Önbellek anahtarı, nesne sürümünü ve parça konumunu içermelidir; böylece üzerine yazma sonrası eski içeriğin okunması önlenir.

## Kullanım

Tam ve çalıştırılabilir kod için [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs) dosyasına bakın.

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Temizlemeden önce kaldırılacak değeri okuyabilirsiniz
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Temizlenen key={key} val={val}");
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

  // Ardından temizlemeyi tetikleyecek bir girdi daha yaz
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Boyut Parametreleri

`set` içindeki `size`, değerin kendisinin kapladığı bayt sayısını belirtir. Önbellek her kayıt için `ENTRY_OVERHEAD` (96 bayt) sabit maliyetini otomatik olarak ekler ve bütçeye yansıtır.

Tek bir kayıt, maliyetleriyle birlikte bütçeyi aşıyorsa yazılmaz. Anahtar zaten var ise eski kayıt kaldırılır ve geri çağrım tetiklenir.

Bütçe yalnızca kayıt defter tutma toplamını sınırlar. Konteyner ayrılmış alanı, istatistik tabloları ve beyan edilmemiş yığın dağıtımları gerçek bellek kullanımını etkiler. Büyük nesneler önbelleğe alınırken parça bazlı ölçüm yapılabilir, böylece `u32` aralığını aşan uzunlukların kısaltılması önlenir.

## Elem Geri Çağrımı

`OnRm`, silme veya elemiş işleminden önce tetiklenir; kaldırılmak üzere olan değer `cache.peek(key)` ile okunabilir. Geri çağrı yalnızca salt okunur bir önbellek referansı alır, önbellek durumunu değiştiremez. Barındırılabilir bir üstü yazma geri çağrımı tetiklemez.

Geri çağrı gerekmediğinde `Lhd::new(max)` kullanılır; varsayılan geri çağrı `NoOnRm` ek bir işlem yapmaz.

## Arayüz

- `Lhd::new(max)`: Belirtilen bayt bütçesine sahip bir önbellek oluşturur.
- `Lhd::with_on_rm(max, on_rm)`: Silme geri çağrımı içeren bir önbellek oluşturur.
- `get(&mut self, key)`: Değeri okur ve isabet istatistiklerini günceller.
- `peek(&self, key)`: Değeri okur, isabet istatistiklerini güncellemez.
- `set(&mut self, key, val, size)`: Kaydı yazar veya günceller; bütçe aşıldığında elemiş işlemi yapılır.
- `rm(&mut self, key)`: Anahtara göre siler.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Bayt bütçesini görüntüleme veya dinamik olarak ayarlama (daraltmada anında LHD'ye göre elemiş işlemi yapılarak `OnRm` tetiklenir), kayıt sayısını ve boş olup olmadığını kontrol etme.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Platformlar arası boş bellek örneklemesi (Linux'ta cgroup v2 ile `/proc/meminfo` birleştirilerek, macOS'ta `host_statistics64` okunarak) ve alt/üst sınır kıstırma, parça eşit dağıtımı ve histerezis titremesizleme içeren uyarlama kapasite denetleyicisi.
- `SizeLru`: Genel önbellek arayüzü; `Lhd` ve `NoCache` tarafından zaten uygulanmıştır.
- `NoCache`: No-op önbellek; genel kodda önbelleği devre dışı bırakmak veya taban değer olarak kullanmak içindir.
- `ENTRY_OVERHEAD`: Kayıt başına sabit maliyet sabiti.

## Tasarım

- Sıcak üstbilgi, soğuk yükle ayrıştırılır. Örnekleme temelli elemiş işlemde yalnızca kayıt başına 16 baytlık üstbilgi dizisi taranır, önbellek satırı isabetsizliği azaltılır.
- Dizin, 32 bitlik özeti ve 32 bitlik yuvayı tek bir `u64` içinde paketler; anahtar yalnızca yükte saklanır, böylece tekrarlı klonlama önlenir. Doğrusal sondalama, geriye taşımalı silme ile birlikte kullanılır; mezar yığılması oluşmaz.
- Yük, anahtarın özet değerini saklar; elemiş işlem ve son kaydı taşımada nesne yolu yeniden taranmaz.
- Soğuk başlangıçta salt okunur yoğunluk tablosu paylaşılmaktadır. Her yaş sınıfı için isabet, elemiş ve yoğunluk dizileri ihtiyaç halinde ayrılır. Dönemsel azalma yalnızca etkinleştirilmiş sınıfları işler.
- Küçük önbelleklerde adaylar gezilir, büyük önbelleklerde rastgele örnekleme yapılır; en fazla 256 kayıt karşılaştırılır. Sıfır yoğunlukla karşılaşıldığında işlem durur. Mevcut bir kaydı genişletirken önce aday kümesinden çıkarılır, böylece anında elemiş edilmesinden kaçınılır.

## Karmaşıklık

Özet dağılımı düzgün ve anahtar uzunluğu sabitse, sorgu ve silme için beklenen süre O(1)'dir. Tek bir yazma e kayıt elemiş ediyorsa, beklenen ortalama süre O(1 + e)'dir. Uzun anahtarlar için özet ve karşılaştırma maliyetleri de dikkate alınmalıdır; geri çağrımlar, çözümlemeler ve dönemsel istatistik güncellemeleri de tek gecikmeyi etkiler.

Sürekli diziler ve dizin, geçmişte görülen en yüksek kayıt sayısıyla orantılı yer kaplar; silme sonrası kapasite korunur. Her istatistik dizisi 16 KiB yer kaplar; tümü etkinleştirildiğinde örneğe düşen toplam 672 KiB'tir.

Örnekleme için [fastrand](https://crates.io/crates/fastrand), özet hesaplama için [ihash](https://crates.io/crates/ihash) bağımlılığı kullanılır.

## Arka Plan

1966'da László Bélády, MIN/OPT adı verilen optimum önbellek elemiş stratejisini ortaya koymuştur: gelecekte en geç erişilecek kayıt elemiş edilir. Bu strateji gelecek isteklerin önceden bilinmesini gerektirdiğinden doğrudan uygulanamaz.

2018'de Nathan Beckmann ve meslektaşları, NSDI'de [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) başlıklı makaleyi yayımlamış; önbellek elemişini sabit bellek altında isabet sayısını azami kılmaya dönük bir optimizasyon sorunu olarak modellemiş, geçmiş erişimlerden beklenen isabet sayısını tahmin edip kayıt boyutuna bölerek isabet yoğunluğunu hesaplamış ve bu yoğunluğa göre elemiş edilecek kaydı belirlemiştir.
