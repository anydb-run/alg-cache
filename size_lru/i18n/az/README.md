# size_lru

Dəyişən uzunluqlu obyektləri bayt büdcəsinə əsasən keşdə saxlayın. LHD son çıxış intervalına və tarixi uyğunluq məlumatlarına əsasən bayt başına gözlənilən uyğunluq sayı daha aşağı olan qeydləri üstünlüklə çıxarır.

Obyekt anbarı ondan metadataları və ya aktiv hissələri keşdə saxlamaq üçün istifadə edə bilər. Keş açarı obyektin versiyasını və hissənin yerləşməsini ehtiva etməlidir ki, üzərinə yazmadan sonra köhnə məzmunun oxunmasının qarşısı alınsın.

## İstifadə

Tam işləyən kod üçün [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs) faylına baxın.

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Çıxarmadan əvvəl çıxarılacaq dəyəri oxumaq olar
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Çıxarılır key={key} val={val}");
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

  // Sonra çıxarmanı işə salmaq üçün bir qeyd daha yazın
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Ölçü parametrləri

`set` metodunun `size` parametri dəyərin özünün tutduğu bayt sayını göstərir. Keş hər qeyd üçün avtomatik olaraq `ENTRY_OVERHEAD` (96 bayt) sabit xərc əlavə edir və bunu büdcəyə daxil edir.

Tək bir qeyd xərci ilə birlikdə büdcəni aşdıqda yazılmır. Əgər bu açar artıq mövcuddursa, köhnə qeyd çıxarılır və geri çağırma işə salınır.

Büdcə yalnız qeydlərin hesablanmış ümumi məbləğini məhdudlaşdırır. Konteynerin ehtiyat sahəsi, statistik cədvəllər və bəyan edilməmiş yığın ayırmaları faktiki yaddaş tutumuna təsir göstərə bilər. Böyük obyektləri keşdə saxlayarkən onları hissələr üzrə hesablamaq `u32` diapazonunu aşan uzunluqların kəsilməsinin qarşısını ala bilər.

## Çıxarma geri çağırması

`OnRm` silinmə və ya çıxarmadan əvvəl işə salınır; `cache.peek(key)` vasitəsilə çıxarılacaq dəyəri oxumaq olar. Geri çağırma yalnız keşin yalnız-oxunma istinadını alır və keşin vəziyyətini dəyişə bilməz. Yerində sığan üzərinə yazma geri çağırmanı işə salmır.

Geri çağırma tələb olunmadıqda `Lhd::new(max)` istifadə edin; standart `NoOnRm` geri çağırması əlavə hərəkət etmir.

## İnterfeys

- `Lhd::new(max)`: Göstərilən bayt büdcəsi ilə keş yaradır.
- `Lhd::with_on_rm(max, on_rm)`: Silinmə geri çağırması olan keş yaradır.
- `get(&mut self, key)`: Dəyəri oxuyur və uyğunluq statistikasını yeniləyir.
- `peek(&self, key)`: Dəyəri oxuyur, uyğunluq statistikasını yeniləmir.
- `set(&mut self, key, val, size)`: Qeydi yazır və ya yeniləyir; büdcə aşdıqda çıxarır.
- `rm(&mut self, key)`: Açar üzrə silir.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Bayt büdcəsini göstərir və ya dinamik tənzimləyir (tutum azaldıldıqda dərhal LHD ilə çıxarır və `OnRm` işə salınır), qeyd sayını və boş olub-olmadığını yoxlayır.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Platformalararası boş yaddaş nümunələməsi (Linux-da cgroup v2 və `/proc/meminfo` birləşdirilir, macOS-da `host_statistics64` oxunur) və aşağı və yuxarı sərhəd kəsməsi, hissələr üzrə bərabər paylama və histerezisli titrəmə əleyhinə mexanizmi olan adaptiv tutum nəzarətçisi.
- `SizeLru`: Ümumi keş interfeysi; `Lhd` və `NoCache` tərəfindən həyata keçirilib.
- `NoCache`: Heç bir əməliyyat aparmayan keş; generik kodda keşi söndürmək və ya baza xətti kimi istifadə etmək olar.
- `ENTRY_OVERHEAD`: Hər qeyd üçün sabit xərc sabiti.

## Dizayn

- İsti metadata soyuq yükdən ayrılır. Nümunə əsaslı çıxarma zamanı yalnız hər biri 16 bayt olan metadata massivi skan edilir ki, keş sətri uyğunsuzluqları azalsın.
- İndeks 32 bitlik heşi və 32 bitlik yuvanı bir `u64` daxilində yığır; açar yalnız yükdə saxlanılır ki, təkrar klonlamanın qarşısı alınsın. Xətti zondlama və geriyə sürüşdürməklə silmə istifadə olunur, məzar daşı yığılması yoxdur.
- Yük açarın heş dəyərini saxlayır; çıxarma və sonuncu qeydi köçürmə zamanı obyekt yolunu yenidən skan etməyə ehtiyac qalmır.
- Soyuq başlanğıcda yalnız-oxunma sıxlıq cədvəli paylaşılır. Hər yaş kateqoriyası üzrə uyğunluq, çıxarma və sıxlıq massivləri tələb üzrə ayrılır. Dövri zəiflətmə yalnız aktivləşdirilmiş kateqoriyaları emal edir.
- Kiçik keşlər namizədləri gəzir, böyük keşlər təsadüfi nümunə götürür və ən çoxu 256 qeydi müqayisə edir. Sıfır sıxlıqla qarşılaşdıqda dayanmaq olar. Mövcud qeydi böyüdərkən əvvəlcə onu namizədlər dəstindən çıxarın ki, dərhal çıxarılmasının qarşısı alınsın.

## Mürəkkəblik

Heş bərabər paylandıqda və açar uzunluğu sabit olduqda sorğu və silinmənin gözlənilən vaxtı O(1)-dir. Bir yazma e qeydi çıxardıqda gözlənilən amortizasiya olunmuş vaxt O(1 + e)-dir. Uzun açarlar üçün heşləmə və müqayisə xərcləri də nəzərə alınmalıdır; geri çağırma, destruktor və dövri statistika yeniləmələri də tək gecikməyə təsir edir.

Kəsilməz massivlər və indeksin tutumu tarixi pik qeyd sayı ilə mütənasibdir; silinmədən sonra tutum saxlanılır. Hər statistik massiv 16 KiB tutur; hamısı aktiv olduqda hər nüsxə üçün cəmi 672 KiB təşkil edir.

Nümunələmə üçün [fastrand](https://crates.io/crates/fastrand), heş hesablama üçün [ihash](https://crates.io/crates/ihash) asılılıqlarından istifadə olunur.

## Fon

1966-cı ildə László Bélády optimal keş çıxarma strategiyası MIN/OPT-u təklif etdi: gələcəkdə ən gec istifadə olunacaq qeydi çıxarır. Bu strategiya gələcək sorğuları əvvəlcədən bilməyi tələb etdiyi üçün birbaşa həyata keçirilə bilməz.

2018-ci ildə Nathan Beckmann və başqaları NSDI-də [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) məqaləsini dərc etdilər; onlar keş çıxarmasını sabit yaddaş şəraitində uyğunluq sayını maksimumlaşdırma optimallaşdırma məsələsi kimi modelləşdirdilər, tarixi çıxışlardan istifadə edərək gözlənilən uyğunluq sayını təxmin etdilər, sonra qeydin ölçüsünə bölərək uyğunluq sıxlığını aldılar və buna əsasən çıxarılacaq obyekti seçdilər.
