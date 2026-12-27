# heavy_keeper

`no_std`-keskkonna jaoks mõeldud püsiva mälu soojakontide võtmeseirur, mis rakendab HeavyKeeperi eksponentsiaalse lagunemise algoritmi.

Salvestab sõrmejäljed ja arvestid fikseeritud suurusega SoA-vahemiku tabelis ning haldab Top-K-d piiratud minimaalsel kuhjal; külmade võtmete kirjutamisel ei toimu kuhja eraldamist.

Toetab [fearless_simd](https://crates.io/crates/fearless_simd) kaudu partiihaaval lagunemise ja partiihaaval hindamise kiirendamist; hašiarvutuses kasutatakse [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Omadused

- Fikseeritud mälukasutus: vahemiku tabelis salvestatakse `fp_li` ja `count_li` eraldi; tabeli suurus ja Top-K pesad määratakse loomise ajal
- Eksponentsiaalne lagunemine: kompilatsiooni ajal arvutatakse lagunemistõenäosus fikseeritud koma tabeli abil; sisaldab deterministlikku `xorshift64*` pseudajuhtmeallikat; käitamisel ei kasuta ujukomaarvutust
- Külmade võtmete null-eraldus: võtme baitide koopia eraldatakse ainult siis, kui võti siseneb või asendab piiratud minimaalsel kuhjal
- Portatiivne vektoriseerimine: `fearless_simd` abil täidetakse partiihaaval poolest lagunemist ja partiihaaval sageduse hindamist; `std` väljalülitamisel lülitatakse automaatselt ümber skalaarsele implementatsioonile
- Null ohutut koodi: kirjutatud puhtalt ohutust Rusti; piirparameetrid piirduvad automaatselt, paanikat ei käivitata

## Kasutusnäide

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

  // Väljastab fikseeritud tabeli suuruse, kuhja läve ja ühe võtme hinnangulise väärtuse
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Hindab partiihaaval eelarvutatud hašide hulka
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Väljastab soojakontid arvestite järgi kahanevas järjekorras
  println!("top_li        : {:?}", tracker.top_li());

  // Teostab üldise poolest lagunemise ja tühjendab struktuuri taaskasutamiseks
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Liidesed

- `HeavyKeeper::new(k, width, depth)`: loob seiruri määratud Top-K ülempiiri, vahemiku laiuse ja ridade arvuga; laius ja ridade arv piirduvad automaatselt ning laius ümardatakse üles kahe astmeks
- `HeavyKeeper::with_k(k)`: loob seiruri vaikimisi L1 püsivas seadistuses
- `record(key)`: arvutab haši ja registreerib võtme esinemise; tagastab praeguse hinnangulise sageduse
- `record_with_hash(hash, key)`: registreerib võtme esinemise eelarvutatud hašiga; pääseb minimaalsele kuhjale juurde ainult siis, kui võti võib siseneda Top-K-sse
- `record_hash(hash)`: uuendab ainult vahemiku tabeli arvestit, puudutab Top-K kuhja
- `estimate(key)`: tagastab võtme praeguse hinnangulise sageduse
- `estimate_hash(hash)`: tagastab hinnangulise sageduse eelarvutatud haši põhjal
- `estimate_batch(hash_li, out)`: vektoriseeritud partiihaaval hašisageduste hindamine ühiste eesliidete vahemikus
- `decay_all()`: kasutab `fearless_simd`-i, et nihutada vahemiku ja Top-K arvestid tervikuna poole võrra paremale ning eemaldada nullistunud kirjed
- `decay_all_scalar()`：skalaarse viideimplementatsiooni üldine poolestusaeg, mida kasutatakse võrdlus- ja kontrolliks
- `top_li()`：tagastab hinnangulise sageduse järgi kahanevas järjekorras järjestatud kuumade võtmete lõiku ja arvu
- `min_top_count()`：tagastab täielikult täidetud minimaalse hunniku vähima arvu; kui hunnik pole täielik või ülempiir on null, tagastab nulli
- `clear()`：tühjendab ämbrite tabeli, Top-K ja juhusliku allika oleku
- `memory_bytes()`：tagastab ämbrite tabeli ja Top-K pesade fikseeritud baitmahtu, välja arvatud juba reserveeritud kuumade võtmete muutliku pikkusega baitide sisu
