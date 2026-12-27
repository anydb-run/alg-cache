# heavy_keeper

Pastovios atminties karštųjų raktų sekiklis, skirtas `no_std` aplinkai, įgyvendinantis HeavyKeeper eksponentinio slopinimo algoritmą.

Fiksuoto dydžio SoA kibirų lentelėje saugomi pirštų atspaudžiai ir skaičiavimai; Top-K elementams prižiūrėti naudojamas ribotas minimalusis krūva, o šaltų raktų įrašymui krūva nepaskirstoma.

Masinį slopinimą ir masinį vertinimą galima paspartinti naudojant [fearless_simd](https://crates.io/crates/fearless_simd), o maišos skaičiavimams naudojamas [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Savybės

- Fiksuota atminties apimtis: kibirų lentelėje `fp_li` ir `count_li` saugomi atskirai; lentelės talpa ir Top-K lizdai nustatomi sukūrimo metu.
- Eksponentinis slopinimas: kompiliacijos metu slopinimo tikimybė apskaičiuojama fiksuoto kablelio skaičiavimo lentele; integruotas deterministinis `xorshift64*` pseudosutiktinių duomenų šaltinis; vykdymo metu nenaudojama skaitmeninio kablelio aritmetika.
- Šaltiems raktams nereikia paskirstymo: raktų baitų kopijos paskirstomos tik tada, kai raktas patenka į ribotąjį minimalųjį krūvą arba jį pakeičia.
- Perkeliamas vektorizavimas: masinis pusinės gyvavimo trukmės slopinimas ir masinis dažnio vertinimas atliekami naudojant `fearless_simd`; išjungus `std`, automatiškai grįžtama prie skaliarinio įgyvendinimo.
- Nėra nesaugaus kodo: visiškai saugiu Rust parašyta; iš ribų parametrai automatiškai suglaustomi, panika nesukeliama.

## Naudojimo pavyzdys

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

  // Išvedama fiksuota lentelės talpa, krūvos slenkstinė vertė ir vieno rakto įvertinta vertė.
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Masiniu būdu įvertinama iš anksto apskaičiuotų maišų grupė.
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Karštieji raktai išvedami mažėjančia skaičiavimo tvarka.
  println!("top_li        : {:?}", tracker.top_li());

  // Atliekamas bendras pusinės gyvavimo trukmės slopinimas, duomenys išvalomi ir naudojami iš naujo.
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Sąsajos aprašymas

- `HeavyKeeper::new(k, width, depth)`: sukuria sekiklį su nurodytu Top-K viršutiniu limitu, kibirų plotiu ir eilučių skaičiumi; plotis ir eilučių skaičius automatiškai suglaustomi, o plotis suapvalinamas aukštyn iki artimiausios 2 laipsnio reikšmės.
- `HeavyKeeper::with_k(k)`: sukuria sekiklį su numatytąja L1 rezidavimo konfigūracija.
- `record(key)`: apskaičiuoja maišą ir registruoja vieną rakto pasirodymą, grąžindama dabartinį įvertintą dažnį.
- `record_with_hash(hash, key)`: registruoja rakto pasirodymą naudodama iš anksto apskaičiuotą maišą; minimalusis krūva pasiekiamas tik tada, kai raktas gali patekti į Top-K.
- `record_hash(hash)`: atnaujina tik kibirų lentelės skaičiavimus, nepasiekdamas Top-K krūvos.
- `estimate(key)`: grąžina dabartinį įvertintą rakto dažnį.
- `estimate_hash(hash)`: grąžina įvertintą dažnį pagal iš anksto apskaičiuotą maišą.
- `estimate_batch(hash_li, out)`: vektorizuotas masinis maišų dažnių vertinimas bendrojo prefikso diapazone.
- `decay_all()`: naudojant `fearless_simd` kibirų ir Top-K skaičiavimai bendrai sulydomi dešinėn perpus, o nuliniai įrašai pašalinami.
- `decay_all_scalar()`: skaliarinė bendro pusinės gyvavimo trukmės slopinimo etaloninė versija, naudojama palyginimui ir patikrinimui.
- `top_li()`: grąžina karštųjų raktų pjūvį ir jų skaičiavimus, surūšiuotus mažėjančiu įvertinto dažnio tvarka.
- `min_top_count()`: grąžina minimalų skaičiavimą pilnoje minimaliojoje krūvoje; jei krūva nėra pilna arba viršutinis limitas yra nulis, grąžinamas nulis.
- `clear()`: išvalo kibirų lentelę, Top-K ir atsitiktinių duomenų šaltinio būseną.
- `memory_bytes()`: grąžina fiksuotą kibirų lentelės ir Top-K lizdų talpą baitais, neįskaitant jau išsaugotų karštųjų raktų kintamo ilgio baitų.
