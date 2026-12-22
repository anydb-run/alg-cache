# s3fifo

Bait kaalu alusel tasustatav, skaneerimisreostust vähendav S3-FIFO ühepoolne mälupuhver.

Põhineb S3-FIFO kolmepesalise struktuuril (small-pesa neelab ühekordsed järjestikused skaneerimised, main-pesa hoiab sagedase juurdepääsuga populaarsed kirjed, ghost-pesa salvestab small-pesast eemaldatud kokkuvõtted, et võimaldada korduvjuurdepääsu korral otseülesviimist), säilitades kirjutamisel ja eemaldamisel rangelt, et kogu baitide kasutus jääks lubatud piirist alla. Sisemiselt kasutatakse ühekordset hashtindeksit, sisseehitatud kaksiksuunalist pesa ja pesade taaskasutust, vältides populaarsetel teedel võtmekloonimist ja korduvaid hashtarvutusi.

## Kasutusnäide

```rust
use s3fifo::S3Fifo;

fn main() {
  // Looge 1000 baiti maksimaalse mahutavusega puhver (small-pesa mahub umbes 100 baiti, main-pesa umbes 900 baiti).
  let mut cache = S3Fifo::new(1000);

  // Kirjutage populaarsed kirjed ja suurendage nende juurdepääsutehete arvu get abil.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek ainult loeb väärtuse ega suurenda juurdepääsutehete arvu.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Ühekordne järjestikune skaneerimine täidab small-pesa ega eemalda main-pesas olevaid populaarseid kirjeid.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Vähendage tööajal eelarvet; ülejääv osa eemaldatakse kohe vastavalt reeglitele.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Kustutage kirjed aktiivselt ja tühjendage puhver.
  let removed = cache.remove(&3);
  println!("removed key 3: {removed:?}");
  cache.clear();
  println!(
    "after clear -> empty: {}, used_byte: {}",
    cache.is_empty(),
    cache.used_byte()
  );
}
```

## Liidese kirjeldus

- `S3Fifo::new`: loob määratud maksimaalse baitieelarvega puhveriinstantsi (miinimum 1 bait).
- `max_byte` ja `used_byte`: päringud praeguse eelarvepiiri ja kasutatud baitide arvu kohta.
- `len` ja `is_empty`: päringud praeguste ellujäänud kirjete arvu ja tühjuse oleku kohta.
- `set_max_byte`: kohandab dünaamiliselt baitieelarvet ja eemaldab kohe ülejäävad kirjed.
- `get` ja `peek`: loevad puhvri väärtuse; `get` suurendab juurdepääsutehete arvu, `peek` ei muuda eemaldamise olekut.
- `insert`: kirjutab või ületab kirje määratud `weight_byte` kaaluga; kui üksik kirje ületab piiri, kustutatakse vana võti ja tagastatakse `false`.
- `remove` ja `clear`: eemaldavad määratud võtme ja vabastavad baitide arvu või tühjendavad kõik kirjed ja ghost-kaustepidamised.

## Sõltuvused

- [ihash](https://crates.io/crates/ihash)
