# tinylfu

'n Konstante-geheue-TinyLFU-frekwensie-toelatingsfilter, gebaseer op 'n telling-min-teken, 'n wagter-Bloom-filter en periodieke halwing-verval, wat enkele-skandering-verkeer met uiters lae geheue-overspanning blokkeer en sodoende die kassie-trefkoers verhoog.

Ondersteun uitvoering in 'n nie-standaardbibliotek-omgewing; halwing-verval en nulstel word versnel deur vektorinstruksies van [fearless_simd](https://crates.io/crates/fearless_simd), ruwe sleutelhasj word verskaf deur [ihash](https://crates.io/crates/ihash), en oor die volle lengte sonder onveilige kode.

${ ./bench.md }

## Voorbeeldgebruik

```rust
use tinylfu::TinyLfu;

fn main() {
  // Stel die filter in met ongeveer 1024 aktiewe items.
  let mut filter = TinyLfu::new(1024);

  // Teken 'n warm sleutel meer as een keer, en 'n koue sleutel slegs een keer.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Vra die frekwensie-skatting van 'n enkele item op.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Stel slegs toe as die kandidaat-frekwensie streng hoër is as dié van die item wat uitgewis word.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Batch-teen voor-hasj-sleutels op en query hulle in batches.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Halveer die teken deur vektorinstruksies en nulstel die wagterfilter.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Koppelvlakbeskrywing

- `TinyLfu::new`: lei outomaties die teken-breedte, wagter-bit-breedte en halwing-drempel af op grond van die verwagte warm-sleutel-skaal.
- `TinyLfu::with_params`: spesifiseer ekspliesite die teken-breedte, wagter-bit-breedte en verval-drempel; rond outomaties na bo af na 'n mag van twee en hanteer nulwaardes of uiters klein parameters veilig; as die wagter-bit-breedte nul is, word wagter-filtreering oorslaan; as die drempel nul is, word outomatiese halwing afgeskakel.
- `record_hash`, `record_key`: Teken 'n enkele toegang en gee die huidige versadigde frekwensie-skatting terug.
- `record_batch`: Batch-teen voor-hasj-sleutels op; volg 'n verskeelde vinnige pad binne intervalle waar geen vervalvenster geaktiveer word nie.
- `estimate_hash`, `estimate_key`: Vra die huidige frekwensie-skatting vir 'n enkele item op.
- `estimate_batch`: Batch-voeg die frekwensie-skattings van die oorklap-voorvoegsel van twee snye op 'n verskeelde manier op.
- `admit_hash`, `admit_key`: Gee waar terug wanneer die kandidaat-frekwensie streng hoër is as dié van die uitgewiste item.
- `reset`: Gebruik vektorinstruksies om die teken-rekeners gelykmatig te halveer, nulstel die wagterfilter en halveer die steekproeftelling.
- `clear`: Nulstel die teken, wagterfilter en steekproeftelling.
- `memory_bytes`: Gee die aantal resie-geheue-byte terug wat deur die teken- en wagterbuffer beslaan word.

## Belangrike ontwerpsaspekte

- Frekwensietelling gebruik vier-bit versadigende tellers met 'n vaste boonste beperking van vyftien, om te voorkom dat hotspot-sleutels oor lang termyn monopoliseer en om 'n uiters klein geheue-voetafdruk te handhaaf.
- In elke agt-byte-blok word vier reëls tellers ingepak, sodat 'n enkele opvraag en opdatering binne dieselfde kassie-lyn val, terwyl buite-aan 'n aaneenlopende byte-reeks vertoon word om vektor-halwing te fasiliteer.
- Die wagterfilter vaf sleutels wat vir die eerste keer voorkom af en voorkom dat eenmalige skandering-data die hoof-teken besoedel; dit word gelyktydig nulgestel tydens halwing.
- Die `std`-eienskap word standaard ingeskakel om vektor-instruksiesetoute dinamies te probeer; nadat die standaard-eienskappe uitgeskakel is, word teruggeval na 'n suiwer veilige skalar-pad, ten volle kompatibleerbaar met nie-standaardbibliotek-omgewings.
