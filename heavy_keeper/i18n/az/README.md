# heavy_keeper

`no_std` mühiti üçün daimi yaddaşda saxlanılan populyar açar izləyicisi; HeavyKeeper-in eksponensial sönümlənmə alqoritmini həyata keçirir.

Barmaqlıqları və sayımları sabit ölçülü SoA vedrə cədvəlində saxlayır, Top-K-ni məhdud minimum yığımla idarə edir; soyuq açarların yazılması zamanı sıfır yığın ayrılması baş verir.

[fearless_simd](https://crates.io/crates/fearless_simd) vasitəsilə toplu sönümlənmə və toplu qiymətləndirmənin sürətləndirilməsini dəstəkləyir; həş hesablamaq üçün [ihash](https://crates.io/crates/ihash) istifadə olunur.

${ ./bench.md }

## Xüsusiyyətlər

- Sabit yaddaş tutumu: vedrə cədvəli `fp_li` və `count_li` üzrə ayrı-ayrı saxlanılır; cədvəlin tutumu və Top-K yuvaları yaradılarkən müəyyənləşdirilir
- Eksponensial sönümlənmə: sönümlənmə ehtimalı kompilyasiya zamanı sabit nöqtəli cədvəl vasitəsilə hesablanır; daxili deterministik `xorshift64*` psevdotəsadüfi mənbəyə malikdir, işləmə zamanı nöqtəli əməliyyatlardan istifadə olunmur
- Soyuq açarlar üçün sıfır ayrılma: açarın bayt nüsxəsi yalnız o, məhdud minimum yığıma daxil olduqda və ya oradakı bir açarı əvəz etdikdə ayrılır
- Portativ vektorlaşdırma: `fearless_simd` vasitəsilə toplu yarımfəsil sönümlənməsi və toplu tezlik qiymətləndirməsi həyata keçirilir; `std` söndürüldükdə avtomatik olaraq skalyar reallaşdırmaya keçilir
- Sıfır təhlükəli kod: tamamilə təhlükəsiz Rust ilə yazılıb; kənar qiymətlər avtomatik olaraq məhdudlaşdırılır və panikaya səbəb olmur

## İstifadə nümunəsi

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

  // Sabit cədvəl tutumunu, yığın həddini və tək açarın qiymətləndirmə nəticəsini çıxarır
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Əvvəlcədən hesablanmış həşlər qrupunu toplu şəkildə qiymətləndirir
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Populyar açarları sayım qiymətlərinə görə azalan sırayla çıxarır
  println!("top_li        : {:?}", tracker.top_li());

  // Ümumi yarımfəsil tətbiq edir vəziyyəti təmizləyərək yenidən istifadəyə hazır edir
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Arayüz izahı

- `HeavyKeeper::new(k, width, depth)`: müəyyən edilmiş Top-K limiti, vedrə eni və sıra sayı ilə izləyici yaradır; en və sıra sayı avtomatik olaraq məhdudlaşdırılır, en isə yuxarıya doğru ikiyə dərəcəsi ilə yuvarlaqlaşdırılır
- `HeavyKeeper::with_k(k)`: standart L1 yerləşdirmə konfiqurasiyasından istifadə edərək izləyici yaradır
- `record(key)`: həşi hesablayır və açarın bir dəfə meydana çıxmasını qeydə alır, cari qiymətləndirilmiş tezliyi qaytarır
- `record_with_hash(hash, key)`: əvvəlcədən hesablanmış həşlə açarın meydana çıxmasını qeydə alır; minimum yığıma yalnız Top-K-yə daxil ola biləcəyi halda müraciət edir
- `record_hash(hash)`: yalnız vedrə sayımlarını yeniləyir, Top-K yığına toxunmur
- `estimate(key)`: açarın cari qiymətləndirilmiş tezliyini qaytarır
- `estimate_hash(hash)`: əvvəlcədən hesablanmış həşə əsasən qiymətləndirilmiş tezliyi qaytarır
- `estimate_batch(hash_li, out)`: ortaq prefiks diapazonundakı həş tezliklərini vektorlaşdırılmış şəkildə toplu qiymətləndirir
- `decay_all()`: `fearless_simd` vasitəsilə vedrə sayımlarını və Top-K sayımlarını ümumilikdə yarıya endirir, sıfırlanmış elementləri də çıxarır
- `decay_all_scalar()`: müqayisə və yoxlama üçün skalyar istinad reallaşdırması əsasında həyata keçirilən ümumi yarımfəsil əməliyyatı
- `top_li()`: qiymətləndirilmiş tezliyə görə azalan sıraya düzülmüş populyar açar dilimini və onların sayımlarını qaytarır
- `min_top_count()`: dolu minimum yığmdakı ən kiçik sayımı qaytarır; yığın dolu deyilsə və ya limit sıfırdırsa, sıfır qaytarır
- `clear()`: vedrə cədvəlini, Top-K-ni və təsadüfi mənbənin vəziyyətini təmizləyir
- `memory_bytes()`: vedrə cədvəli və Top-K yuvalarının sabit bayt tutumunu qaytarır; ehtiyatda saxlanılmış populyar açarların dəyişkən uzunluqlu bayt məzmununu daxil etmir
