# heavy_keeper

Rezidents karsto atslēgu sekotājs `no_std` vidē, kas realizē HeavyKeeper eksponenciālās sadalīšanās algoritmu.

Zimogramas un skaitītājus glabā fiksēta izmēra SoA burku tabulā, kopā ar robežotu minimālo kaudzi Top-K uzturēšanai; aukstas atslēgas rakstīšanai kaudzes piešķīšana ir nulle.

Atbalsta masu sadalīšanās un masu novērtējuma paātrinājumu caur [fearless_simd](https://crates.io/crates/fearless_simd), haša aprēķinam izmanto [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Īpašības

- Fiksēta atmiņas izmantošana: burku tabulā `fp_li` un `count_li` glabā atsevišķi, tabulas kapacitāte un Top-K vietas noteiktas izveides brīdī
- Eksponenciālā sadalīšanās: kompilācijas periodā fiksētās precizitātes tabulu meklējums nosaka sadalīšanās varbūtību, iebūvēts determinists `xorshift64*` pseudo-nejaušīgo skaitļu avots, darbības laikā bez peldošā komata operācijām
- Aukstas atslēgas nulle piešķīšana: atslēgas bajtu kopiju piešķir tikai tad, ja atslēga ienāk vai aizstāj elementu robežotajā minimālajā kaudzē
- Pārnēsājama vektorizācija: masu pusdebes sadalīšanos un masu frekvenču novērtējumus veic caur `fearless_simd`, izslēdzot `std` automātiski pāriet uz skalāro implementāciju
- Nulle neaizsargāta koda: rakstīts tīrā drošajā Rust, robežas parametri automātiski ierobežoti, paniku nerod

## Lietošanas demonstrācija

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

  // Izdrukā fiksēto tabulas kapacitāti, kaudzes slieksni un vienas atslēgas novērtēto frekvenci
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Masu novērtē iepriekš aprēķinātu hašu kopumam
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Izdrukā karstās atslēgas dilstošā skaitītāja secībā
  println!("top_li        : {:?}", tracker.top_li());

  // Veic vispārīgu pusdebesi un notīra atkārtotas izmantošanai
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Interfeisa apraksts

- `HeavyKeeper::new(k, width, depth)`: izveido sekotāju ar norādītu Top-K robežu, burku platumu un rindu skaitu; platums un rindu skaits automātiski ierobežoti, platums noapaļots uz augšu līdz divas pakāpei
- `HeavyKeeper::with_k(k)`: izveido sekotāju, izmantojot noklusēto L1 rezidējošo konfigurāciju
- `record(key)`: aprēķina hašu un reģistrē vienu atslēgas parādīšanos, atgriež pašreizējo novērtēto frekvenci
- `record_with_hash(hash, key)`: ar iepriekš aprēķinātu hašu reģistrē atslēgas parādīšanos, piekļūst minimālajai kaudzei tikai tad, ja atslēga potenciāli var ienākt Top-K
- `record_hash(hash)`: atjauno tikai burku tabulas skaitītājus, nepieskaras Top-K kaudzei
- `estimate(key)`: atgriež atslēgas pašreizējo novērtēto frekvenci
- `estimate_hash(hash)`: atgriež novērtēto frekvenci, balstoties uz iepriekš aprēķinātu hašu
- `estimate_batch(hash_li, out)`: vektorizēta masu hašu frekvenču novērtēšana kopīgā prefiksa diapazonā
- `decay_all()`: ar `fearless_simd` kopumā nobīda pa labi un samazina par pusi burku un Top-K skaitītājus, un izdzēš nullei vienādotus ierakstus
- `decay_all_scalar()`: skalārā atsauces implementācija vispārējai pusdebesi, lietojama salīdzināšanas pārbaudei
- `top_li()`: atgriež karsto atslēgu šķēli un skaitītājus, sakārtotus dilstošā novērtētās frekvences secībā
- `min_top_count()`: atgriež pilnas minimālās kaudzes mazāko skaitītāju, ja kaudze nav pilna vai robeža ir nulle, atgriež nulli
- `clear()`: notīra burku tabulu, Top-K un nejaušīgo skaitļu avota stāvokli
- `memory_bytes()`: atgriež burku tabulas un Top-K vietu fiksēto bajtu kapacitāti, neieskaitot saglabāto karsto atslēgu mainīgā garuma bajtu saturu
