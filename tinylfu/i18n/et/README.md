# tinylfu

Konstantse mälumahuga TinyLFU sageduspõhine pääsufilter, mis põhineb Count-Min sketsil, vaatlus-Bloomi filtril ja perioodilisel pooldamiskäitumisel; blokeerib ühekordse skannimise liikluse äärmiselt madala mälukuluga, suurendades vahemälu osutussuhet.

Töötab standardirakenduseta keskkonnas; pooldamiskäitumine ja nullistamine kiirendatakse [fearless_simd](https://crates.io/crates/fearless_simd) vektorinstruktsioonidega, algne võtme ritsumis pakub [ihash](https://crates.io/crates/ihash), kogu protsessis null ebaturvalist koodi.

${ ./bench.md }

## Kasutusnäide

```rust
use tinylfu::TinyLfu;

fn main() {
  // Initsialiseeri filtr umbes 1024 aktiivse elemendi baasil.
  let mut filter = TinyLfu::new(1024);

  // Kuumeid võtmeid salvestatakse mitu korda, külmi võtmeid üks kord.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Küsitakse ühe elemendi sagedushinnangut.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Pääs toimub ainult siis, kui kandidaadi sagedus on rangelt kõrgem kõrvaldatava elemendi omast.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Ettearitsutud võtmete massiline salvestamine ja massipäring.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Vektorinstruktsioonidega pooldatakse skets ja tühjendatakse vaatlusfilter.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Liidesekirjeldus

- `TinyLfu::new`: ootusliku kuumvõtmete arvult tuletatakse automaatselt sketsi laius, vaatlusfilteri biti laius ja pooldamisepiir.
- `TinyLfu::with_params`: sketsi laius, vaatlusfilteri biti laius ja käitumistase määratakse eksplitsiitselt; väärtused ümmardatakse automaatselt kaksikujärgudele üles ning nullväärtused või äärmiselt väikesed parameetrid käsitlatakse turvaliselt; kui vaatlusfilteri biti laius on null, vaatlusfiltratsioon vahelejäetakse, kui tase on null, autopooldamine lülitatakse välja.
- `record_hash`, `record_key`: salvestatakse üksik külastus ja tagastatakse küllastunud jooksev sagedushinnang.
- `record_batch`: ettearitsutud võtmete massiline salvestamine; käitumistaset mitte aktiveerival intervallil kasutatakse vahelduva kiirtee kaudu.
- `estimate_hash`, `estimate_key`: ühe elemendi jookseva sagedushinnangu päring.
- `estimate_batch`: kahe viilu kattuva eesliina sagedushinnangute massipäring vahelduva moodi.
- `admit_hash`, `admit_key`: tagastab tõese, kui kandidaadi sagedus on rangelt kõrgem kõrvaldatava elemendi omast.
- `reset`: vektorinstruktsioonidega pooldatakse sketsi loendurid ühtlaselt, nullistatakse vaatlusfilter ja pooldatakse valimloendur.
- `clear`: nullistatakse skets, vaatlusfilter ja valimloendur.
- `memory_bytes`: tagastab sketsi ja vaatlusfilteri puhvrite poolt hõivatud ketasmälu baitside arvu.

## Disainipunktid

- Sagedusloendus kasutab neljabitsist küllastuvat loendurit, mille ülemmarg on fikseeritud väärtus 15, et takistada kuume võtme pikaajalist monopoliseerimist ja säilitada äärmiselt väikest mälukasutust.
- Igas kaheksabaitses blokkis on pakendatud neli loenduri rida; üksik päring ja uuendus jäävad samasse vahemälu ritta, samal ajal on väljastpoolt nähtav järjestikune baitside massiiv, mis toetab vektopooldamist.
- Vaatlusfilter tõrjub esmakordselt ilmuvad võtmed, vältimaks ühekordse skannimise andmetest põhisketsi saastumist; pooldamisel nullistatakse see sünkroonselt.
- Vaikimisi on `std` omadus sisse lülitatud vektorinstruktsioonide kogumi dünaamiliseks tuvastamiseks; vaikimisi omaduste väljalülitamisel lülitatakse üle puhtale turvalisele skaalarliini, mis on täielikult ühilduv standardirakenduseta keskkonnaga.
