# tinylfu

TinyLFU filter za prijem na osnovu učestalosti sa konstantnom memorijom, zasnovan na count-min skici, Bloomovom čuvarskom filteru i periodičnom opadanju polovičenjem, koji pri izuzetno niskom trošku memorije preusmerava promet jednokratnog skeniranja i poboljšava stopu pogotka keša.

Podržava pokretanje u okruženju bez standardne biblioteke; polovično opadanje i poništavanje ubrzani su vektorskim instrukcijama putem [fearless_simd](https://crates.io/crates/fearless_simd), sirovo heširanje ključeva obezbeđuje [ihash](https://crates.io/crates/ihash), bez nepouzdanog koda u celom toku.

${ ./bench.md }

## Primer korišćenja

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inicijalizuj filter za otprilike 1024 aktivna unosa.
  let mut filter = TinyLfu::new(1024);

  // Višestruko evidentiraj tople ključeve, jednokratno hladne ključeve.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Upitaj procenjenu učestalost pojedinog unosa.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Prihvati samo kada je učestalost kandidata strogo veća od izbačenog unosa.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Masovno evidentiranje i masovno upitivanje preheširanih ključeva.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Polovično smanji skicu vektorskim instrukcijama i poništi čuvarski filter.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Opis interfejsa

- `TinyLfu::new`: automatski izvodši širinu skice, bitnu širinu čuvara i prag polovičnog opadanja na osnovu očekivane veličine toplih ključeva.
- `TinyLfu::with_params`: eksplicitno zadaje širinu skice, bitnu širinu čuvara i prag opadanja, automatski zaokružuje na gore na stepen dvojke i bezbedno obrađuje nultu ili ekstremno malu vrednost; kad je bitna širina čuvara nula, čuvarski se filter preskače, a kad je prag nula, automatsko polovično opadanje je isključeno.
- `record_hash`, `record_key`: evidentira jedan pristup i vraća trenutnu procenjenu učestalost nakon zasićenja.
- `record_batch`: masovno evidentira preheširane ključeve, koristeći naizmeničnu brzu stazu u opsegu koji nije izazvao prozor opadanja.
- `estimate_hash`, `estimate_key`: Vraća trenutnu procenu učestalosti pojedinog elementa.
- `estimate_batch`: Naizmence masovno upituje procene učestalosti preklapajućih prefiksa dva segmenta.
- `admit_hash`, `admit_key`: Vraća tačno kada je učestalost kandidata strogo veća od učestalosti elementa koji se odbacuje.
- `reset`: Vektorskim instrukcijama podeli sve brojače skice na pola, poništi filter čuvara i podeli broj uzorkovanja na pola.
- `clear`: Poništi skicu, filter čuvara i broj uzorkovanja.
- `memory_bytes`: Vraća broj bajtova heap memorije zauzetih skicom i baferom čuvara.

## Ključni elementi dizajna

- Prebrojavanje učestalosti koristi četvorobitne zasićene brojače sa gornjim limitom fiksnim na petnaest, čime se sprečava dugotrajno dominiranje vrućih ključeva uz izuzetno malo zauzimanje memorije.
- U svakom bloku od osam bajtova spakovano je četiri reda brojača, pa upit i ažuriranje padaju u isti red keša, dok se napolju izlaže kontinuirani niz bajtova radi usklađenosti sa vektorskim deljenjem sa dva.
- Filter čuvara presreće ključeve pri prvom pojavljivanju, sprečavajući da jednokratno skeniranje podataka kontaminira glavnu skicu; prilikom deljenja na pola istovremeno se poništava.
- Podrazumevano je uključena `std` karakteristika radi dinamičke detekcije vektorskog skupa instrukcija; isključivanjem podrazumevanih karakteristika sistem se vraća na čistu sigurnu skalar putanju, sa punom kompatibilnošću sa okruženjima bez standardne biblioteke.
