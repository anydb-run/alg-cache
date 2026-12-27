# tinylfu

Fiksuotos atminties TinyLFU dažnio leidimo filtras, pagrįstas Count-Min brūkšnine, vartų Bulo filtru ir periodišku pusinymu, esant labai mažai atminties sąnaudai, blokuoja vienkartinio skanuavimo srautą ir didina talpos pataisymų tikslumą.

Palaiko veikimą be standartinės bibliotekos aplinkoje; pusinimas ir nulio paskyrimas pagreitinti per [fearless_simd](https://crates.io/crates/fearless_simd) vektorines komandas, pirminis raktų hashtis pateikiamas per [ihash](https://crates.io/crates/ihash), visame procese nenaudojama nepatikima koda.

${ ./bench.md }

## Naudojimo demonstracija

```rust
use tinylfu::TinyLfu;

fn main() {
  // Filtras inicializuojamas maždaug 1024 aktyviems elementams.
  let mut filter = TinyLfu::new(1024);

  // Karšti raktai registruojami kelis kartus, šalti – kartą.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Užklausa vieno elemento dažnio vertinimui.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Leisti tik tada, kai kandidato dažnis griežtai didesnis už pašalinto elemento dažnį.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Masinė registracija ir masinė užklausa iš anksto suhashtuotiems raktais.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Pusinti brūkšninę vektorinėmis komandomis ir išvalyti vartų filtrą.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## API aprašymas

- `TinyLfu::new`: pagal tikėtiną karštų raktų skalią automatiškai apskaičiuojami brūkšninės plotis, vartų bitų plotis ir pusinymo slenkstis.
- `TinyLfu::with_params`: eksplizitus nurodyti brūkšninės plotis, vartų bitų plotis ir nykimo slenkstis; automatiškai suapvalinama iki artimojo didesnio 2 laipsnio ir saugiai apdoromi nuliniai ar labai maži parametrai; kai vartų bitų plotis lygus nuliui, vartų filtravimas praleidžiamas, kai slenkstis lygus nuliui, automatinis pusinimas išjungiamas.
- `record_hash`, `record_key`: registruojamas vienas aplankymas ir grąžinamas dabartinis dažnio vertinimas po prisotinimo.
- `record_batch`: masiškai registruojami iš anksto suhashtuoti raktai; nepasiekus nykimo lango intervaluose naudojamas kirtiminis greitas kelias.
- `estimate_hash`, `estimate_key`: užklausoja vieno elemento dabartinį dažnio vertinimą.
- `estimate_batch`: kirtininiu būdu masiškai užklausoja dviejų pjūvių persidengimo priešpriešio dažnių vertinimus.
- `admit_hash`, `admit_key`: grąžina tiesą, kai kandidato dažnis griežtai didesnis už pašalinto elemento dažnį.
- `reset`: vektorinėmis komandomis brūkšninės skaitikliai vienodai pusinami, vartų filtras išvalomas į nulį ir bandymų skaitiklis pusinamas.
- `clear`: brūkšninė, vartų filtras ir bandymų skaitiklis išvalomi į nulį.
- `memory_bytes`: grąžina brūkšninės ir vartų buferio užimtos krūvos atminties skaičių bajtais.

## Dizaino ypatumai

- Dažnių skaičiavimui naudojami 4 bitų prisotinimo skaitikliai, viršutinė riba fiksuojama penkiolika, užtikrinama, kad karšti raktai ilgą laiką nemonopolizuotų, ir išlaikoma minimali atminties sąnauda.
- Kiekviename 8 baitų bloke pakopuojami keturi eilučių skaitikliai; viena užklausa ir atnaujinimas tenka toje pačioje talpos eilutėje, tuo pat metu išorėje pateikiamas nuoseklus baityų masyvas, tinkamas vektoriniam pusinimui.
- Vartų filtras blokuoja raktus, kurie pasirodo pirmą kartą, išvengiama, kad vienkartinio skanuavimo duomenys taršotų pagrindinę brūkšninę; pusinant, filtras sinchronizuotai išvalomas į nulį.
- Numatytai įjungta `std` savybė dinaminiams vektorinių komandų rinkinių nustatymui; išjungus numatytąsias savybes, grįžtama prie visiškai saugaus skaliaraus kelio, pilnai suderinamo su aplinka be standartinės bibliotekos.
