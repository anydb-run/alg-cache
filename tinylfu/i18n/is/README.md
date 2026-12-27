# tinylfu

Tíðnigreiningssía TinyLFU með föstu minni, byggð á teljara-lágmarksskjá, gæslu-Bloom-síu og reglulegri tvíundarminnkun; stöðvar umferð frá einari yfirferð með afar lítilri minnisnotkun og eykur hleðsluskiptahlutfall.

Styður keyrslu í umhverfi án staðlaða bókasafnsins; tvíundarminnkun og hreinsun eru hraðað með vigurlínum úr [fearless_simd](https://crates.io/crates/fearless_simd), upphaflegur lyklahash er veittur af [ihash](https://crates.io/crates/ihash) og allur kóðinn er án óöruggra hluta.

${ ./bench.md }

## Dæmi um notkun

```rust
use tinylfu::TinyLfu;

fn main() {
  // Stilla síuna fyrir um 1024 virka liði.
  let mut filter = TinyLfu::new(1024);

  // Skráðu heita lykla margsinnis og kalda lykla einu sinni.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Athugaðu tíðnimet eins liðs.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Leyfðu tilgangi aðeins ef tíðni tilboðs er stranglega hærri en tíðni liðsins sem er fjarlægður.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Skráðu og athugaðu fyrirfram hashaða lykla í hópum.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Minnkaðu skjáinn í tvíund með vigurlínum og hreinsaðu gæslusíuna.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Lýsing á viðmótum

- `TinyLfu::new`: Ákvarðar sjálfkrafa breidd skjásins, bitbreidd gæslusíunnar og tvíundarmörkin út frá væntum fjölda heitra lykla.
- `TinyLfu::with_params`: Ákvarðar breidd skjásins, bitbreidd gæslusíunnar og minnkunarmörkin með skýrum hætti; gildi eru sjálfkrafa hækkuð upp í veldi tveggja og núllgildi eða örlítil inntökur eru meðhöndluð á öruggan hátt. Ef bitbreidd gæslusíunnar er núll er gæslusíunni sleppt og ef mörkin eru núll er sjálfvirk tvíundarminnkun slökuð af.
- `record_hash`, `record_key`: Skráðu eina aðgangsviðleitni og skilaðu tíðnimeti eftir mettu.
- `record_batch`: Skráðu fyrirfram hashaða lykla í hópum; innan bilanna þar sem minnkunarbilið hefur ekki verið virkjað er notað fléttaður hraðaleið.
- `estimate_hash`, `estimate_key`: Athugaðu tíðnimet eins liðs.
- `estimate_batch`: Athugaðu tíðnimötur fyrir yfirskurðarformenn tveggja sneiða á fléttaðan hátt.
- `admit_hash`, `admit_key`: Skilaðu sannleiksgildi þegar tíðni tilboðs er stranglega hærri en tíðni liðsins sem er fjarlægður.
- `reset`: Minnkaðu alla teljara skjásins í tvíund með vigurlínum, hreinsaðu gæslusíuna og minnkaðu sýnatökutellurann í tvíund.
- `clear`: Hreinsaðu skjáinn, gæslusíuna og sýnatökutellurann.
- `memory_bytes`: Skilaðu fjölda baita á hrúgu sem skjáinn og gæslusían nota.

## Helstu hönnunareiginleikar

- Tíðniteljararnir eru fjórbita teljarar með fastri hámarksmörkum á fimmtán, til að koma í veg fyrir að heitir lyklar yfirteki kerfið lengi og viðhalda jafnframt afar lítilli minnisnotkun.
- Fjórar raðir teljara eru pakkaðar í áttabita blokk; ein athugun eða uppfærsla fellur í sömu minnislínu og sýnir jafnframt samfellda baitaröð fyrir tvíundarminnkun með vigurlínum.
- Gæslusíun stöðvar lykla sem birtast í fyrsta sinn og kemur þannig í veg fyrir að gögn úr einari yfirferð mengi aðalskjáinn; hún er hreinsuð samtímis þegar tvíundarminnkun fer fram.
- Sjálfgefið er `std`-eiginleikinn virkaður til að greina vigurlínusafn á skynsamlegan hátt; þegar sjálfgefinn eiginleiki er slökkt er farið yfir á örugga skalarleið sem er að fullu samhæf við umhverfi án staðlaða bókasafnsins.
