# s3fifo

S3-FIFO vienos gijos atminties talpykla, apsauganti nuo skenavimo užteršimo ir apmokestinama pagal baitų svorį.

Remiantis S3-FIFO trijų eilių struktūra (small eilė sugeria vienkartinį nuosekląjį skenavimą, main eilė išlaiko dažnai pasiekiamus populiarius elementus, o ghost eilė saugo iš small eilės pašalintų elementų santraukas, kad atnaujinant pasiekimą juos tiesiogiai perkeltų atgal), rašant ir pašalinant elementus griežtai užtikrinama, kad bendras užimtas baitų kiekis neviršytų nustatyto limito. Viduje naudojamas vienkartinis maišos indeksavimas, įterptinė dviguba eilė ir lizdų pakartotinis naudojimas, todėl populiariuose keliuose išvengiama raktų klonavimo ir pakartotinių maišos skaičiavimų.

## Naudojimo pavyzdys

```rust
use s3fifo::S3Fifo;

fn main() {
  // Sukuriama talpykla, kurios viršutinė riba – 1000 baitų (small eilė užima maždaug 100 baitų, main eilė – maždaug 900 baitų).
  let mut cache = S3Fifo::new(1000);

  // Įrašomi populiariausi elementai, o naudojant get didinamas jų pasiekimų dažnis.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek tik nuskaito vertę ir nedidina pasiekimų dažnio.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Vienkartinis nuoseklusis skenavimas papildo small eilę, tačiau neišstumia main eilėje esančių populiarių elementų.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Paleidimo metu sumažinamas biudžetas, o viskas, kas jį viršija, iškart pašalinama pagal nustatytą strategiją.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Elementai pašalinami aktyviai, o talpykla išvaloma.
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

## Sąsajos aprašymas

- `S3Fifo::new`: sukuria talpyklos instanciją su nurodytu didžiausiu baitų biudžetu (mažiausia riba – 1 baitas).
- `max_byte` ir `used_byte`: nuskaito dabartinę biudžeto viršutinę ribą ir jau užimtų baitų skaičių.
- `len` ir `is_empty`: nuskaito dabartinį gyvų elementų skaičių ir patikrina, ar talpykla tuščia.
- `set_max_byte`: dinamiškai pakeičia baitų biudžetą ir iškart pašalina elementus, viršijančius naująją ribą.
- `get` ir `peek`: nuskaito talpyklos vertę; `get` padidina pasiekimų skaičių, o `peek` nekeičia pašalinimo būsenos.
- `insert`: įrašo arba pakeičia elementą pagal nurodytą `weight_byte`; jei vienas elementas viršija limitą, senas raktas pašalinamas ir grąžinama `false`.
- `remove` ir `clear`: pašalina nurodytą raktą ir atleidžia jo baitų skaičių arba išvalo visus elementus bei ghost įrašus.

## Priklausomybės

- [ihash](https://crates.io/crates/ihash)
