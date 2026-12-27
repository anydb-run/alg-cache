# tinylfu

Hidl mewnbynnu amlder TinyLFU ar gylch cof cyson, wedi'i seilio ar draflun cyfrif lleiaf, hidlydd Bloom gwarcheidog a dirywiad hanner cyfnodedig, sy'n atal llif sganiad unwaith ar gost cof eithaf isel ac yn uwchraddio cyfr cwympian y cwc.

Gwyneir gweithredu mewn amgylcheddau heb lefar safonol; mae dirywiad hanner a glirio wedi'u cyflymu gan orchmynfeydd fector [fearless_simd](https://crates.io/crates/fearless_simd), rhoddwir hash allwedd wreiddiol gan [ihash](https://crates.io/crates/ihash), ac mae dim cod anwys ar draws y broses gyfan.

${ ./bench.md }

## Arddangos defnydd

```rust
use tinylfu::TinyLfu;

fn main() {
  // Nodweddu'r hidlydd yn ôl tua 1024 eitem weithredol.
  let mut filter = TinyLfu::new(1024);

  // Cofnodi allwedd poeth nifer o weithiau; cofnodi allwedd oer unwaith.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Ymchwilio at amcangyfrif amlder un eitem.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Mewnbynnu dim ond pan fo amlder y candidd yn uwch na'r eitem a gaddwyd.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Cofnodi a ymchwilio yn gronwyn at allweddi wedi'u hash cyn ymlaen.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Hanner y draflun drwy orchmynfeydd fector a glirio'r hidlydd Bloom gwarcheidog.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Noderiadau rhyngwyneb

- `TinyLfu::new`: Rhediadol yn awtomatig lled y draflun, led meudaid y gwarcheidog a thrwythnod y hanner yn ôl maint yr allweddi poeth sy'n cael eu disgwyl.
- `TinyLfu::with_params`: Bennu'n benodol lled y draflun, led meudaid y gwarcheidog a thrwythnod dirywiad; rhediadol yn awtomatig i fynu'n ddau'n bŵer ac yn prosesu gwertho sero neu ragolydd eithaf bach yn ddiogel; pan fo led meudaid y gwarcheidog yn sero, canslo hidlo'r gwarcheidog; pan fo'r thrwythnod yn sero, cau hanner awtomatig.
- `record_hash`, `record_key`: Cofnodi un ymweld a dychwelyd amcangyfrif amlder cyfredol ar ôl chwyddo.
- `record_batch`: Cofnodi allweddi wedi'u hash cyn ymlaen yn gronwyn; ar ystod heb ddechrau ffenestr dirywiad, dilyn llwybr cyflym gwasganoledig.
- `estimate_hash`, `estimate_key`: Ymchwilio at amcangyfrif amlder cyfredol un eitem.
- `estimate_batch`: Ymchwilio yn gronwyn ar hyd rhagddodiad gorchymysg dwy sleis.
- `admit_hash`, `admit_key`: Dychwelyd gwir pan fo amlder y candidd yn uwch na'r eitem a gaddwyd.
- `reset`: Defnyddio orchmynfeydd fector i hanner cyfrifnyddion y draflun gyffredinol, clirio'r hidlydd Bloom gwarcheidog a hanner y cyfrif samplu.
- `clear`: Clirio'r draflun, y hidlydd Bloom gwarcheidog a'r cyfrif samplu.
- `memory_bytes`: Dychwelyd nifer bythefau cof stac a gymerir gan y draflun a chylchbffer y gwarcheidog.

## Pwyntiau dyluniadol

- Defnyddir cyfrifnydd pedwar bit sy'n chwyddo ar gyfer cyfrifo amlder, gyda'r uchafnwy wedi'i gadw at pump ar ddeg i atal allweddi poeth rhag gael eu heintio dros dywyll a chadw defnydd cof eithaf bach.
- Pachir pedwar rhes o gyfrifnyddion mewn pob bloc wyth bythefn, gan roi un ymchwilio a diweddaru yn yr un rhes cwc, tra'n cyflwyno arae bythefn cysylltiedig yn allanol i gynull hanner fector.
- Mae'r hidlydd Bloom gwarcheidog yn atal allweddi sy'n ymddangos am y tro cyntaf, gan atal data sganiad unwaith rhag heintio'r prif draflun, ac yn cael ei glirio ar yr un pryd â'r hanner.
- Gweithredu'r nodwedd `std` yn rhagosodol i trinwedd dynami set orchmynfeydd fector; ar ôl cau nodwedd rhagosodol, trechliw i llwybr sgalar diogel pur, gydag cydnabod llawn â amgylchedd heb lefar safonol.
