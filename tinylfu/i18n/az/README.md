# tinylfu

Sabit yaddaşlı TinyLFU tezlik qəbul süzgəci Count-Min Sketch, qapıçı Bloom süzgəci və dövri yarıya endirmə əsaslanır; çox aşağı yaddaş xərcləməsi ilə tək keçid skanlanma axınını bloklayır və keş dəstək nisbətini artırır.

Standart kitabxanasız mühitdə işləməyə dəstək verir; yarıya endirmə və sıfırlama [fearless_simd](https://crates.io/crates/fearless_simd) vektor təlimatları ilə sürətləndirilir, xam açar haşı [ihash](https://crates.io/crates/ihash) tərəfindən təmin edilir, bütün prosesdə təhlükəsiz olmayan kod yoxdur.

${ ./bench.md }

## İstifadə nümunəsi

```rust
use tinylfu::TinyLfu;

fn main() {
  // Təxminən 1024 aktiv element üzrə süzgəci təşkil edin.
  let mut filter = TinyLfu::new(1024);

  // İsti açarları bir neçə dəfə qeydə alın, soyuq açarı yalnız bir dəfə qeydə alın.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Tək elementin cari tezlik qiymətini sorğun.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Namizəd tezlik yalnız ləğv edilən elementin tezliyindən qatı yüksək olduqda qəbul edin.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Əvvəlcədən haşlanmış açarları toplu qeydə alın və toplu sorğu edin.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Vektor təlimatları ilə sketçi yarıya endirin və qapıçı süzgəcini təmizləyin.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## İnterfeys təsviri

- `TinyLfu::new`: Gözlənilən isti açar miqyasına əsasən sketç enini, qapıçı bit genişliyini və yarıya endirmə həddini avtomatik çıxarır.
- `TinyLfu::with_params`: Sketç enini, qapıçı bit genişliyini və səpələnmə həddini açıq təyin edir; avtomatik yuxarıya ikiyə qüvvəyə qədər yuvarlaqlaşdırır, sıfır qiymətlər və ya çox kiçik parametrləri təhlükəsiz şəkildə işləyir; qapıçı bit genişliyi sıfır olduqda qapıçı filtrindən keçmək atlanır, hədd sıfır olduqda avtomatik yarıya endirmə söndürülür.
- `record_hash`, `record_key`: Tək keçidi qeydə alır və doymuş cari tezlik qiymətini qaytarır.
- `record_batch`: Əvvəlcədən haşlanmış açarları toplu qeydə alır; səpələnmə pəncərinin tətiklənmədiyi intervalda növbəli (interleave) sürətli yoldan keçir.
- `estimate_hash`, `estimate_key`: Tək elementin cari tezlik qiymətini sorğu edir.
- `estimate_batch`: İki dilimin örtüşən prefiksi üzrə tezlik qiymətlərini növbəli (interleave) şəkildə toplu sorğu edir.
- `admit_hash`, `admit_key`: Namizəd tezlik ləğv edilən elementin tezliyindən qatı yüksək olduqda `true` qaytarır.
- `reset`: Vektor təlimatları ilə sketç sayğaclarını bərkilik yarıya endirir, qapıçı süzgəcini sıfırlayır və nümunə sayğını yarıya endirir.
- `clear`: Sketçi, qapıçı süzgəci və nümunə sayğını sıfırlayır.
- `memory_bytes`: Sketç və qapıçı buferinin zəbt etdiyi yığın yaddaşının bayt sayını qaytarır.

## Dizayn xüsusiyyətləri

- Tezlik sayğacı dörd bitlik doyma sayğacından istifadə edir; yuxarı hədd on beşə (15) qədər sabitləşdirilir, bu da isti açarların uzunmüddətli dominantlığını qarşısını alır və minimal yaddaş işğalını qoruyur.
- Hər səkkiz baytlıq blokda dörd sıra sayğaclar toplanır; tək sorğu və yeniləmə eyni keş sırasına düşür, eyni zamanda xaricə davamlı bayt massivini təqdim edir ki, vektor yarıya endirmə ilə uyğun gəlsin.
- Qapıçı süzgəc ilk dəfə görülmüş açarları bloklayır, tək keçid skanlanma məlumatlarının əsas sketçi çirkləməsinin qarşısını alır; yarıya endirmə zamanı eyni anda sıfırlanır.
- Defolt olaraq `std` xüsusiyyəti aktivləşdirilir ki, vektor təlimat dəsti dinamik aşkarlansın; defolt xüsusiyyətlər söndürüldükdə təhlükəsiz skalyar yola düşür və standart kitabxanasız mühitə tam uyğunlaşır.
