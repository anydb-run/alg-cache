# tinylfu

TinyLFU frekvenca enlase-filtero kun fiksa memoro, bazita je la Minimum Count-skizo, la gardana Bloom-filtero kaj la perioda duoniga malfortiĝo, kaptas trafikon de unufoja skano kun tre malalta memora kosto kaj plibonigas la trafindicon de kaŝmemoro.

Subtenas funkciadon en sen-norma-biblioteka medio; la duoniga malfortiĝo kaj nuligo estas akcelataj per [fearless_simd](https://crates.io/crates/fearless_simd) vektoraj instrukcioj, la ĉefa ŝlosila haŝo estas provata de [ihash](https://crates.io/crates/ihash), tra tuta procezo nula nesecura kodo.

${ ./bench.md }

## Uza demonstrado

```rust
use tinylfu::TinyLfu;

fn main() {
  // Initializu la filteron laŭ ĉirkaŭ 1024 aktivaj elementoj.
  let mut filter = TinyLfu::new(1024);

  // Registru varmajn ŝlosilojn plurfoje, malvarmajn ŝlosilojn nur unufoje.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Demandu la frekvencon takson por unu elemento.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Enlasu nur kiam la frekvenco de la kandidato strikte superas tiun de la ekzilita elemento.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Masu registru kaj masu demandu prehaŝitajn ŝlosilojn.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Per vektoraj instrukcioj duonigu la skizon kaj malplenigu la gardan filteron.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Interfaca priskribo

- `TinyLfu::new`: Aŭtomate derivas la skizan larĝon, la gardan bitlarĝon kaj la duonigan sojlon laŭ la atendata skalo de varmaj ŝlosiloj.
- `TinyLfu::with_params`: Eksplike difinas la skizan larĝon, la gardan bitlarĝon kaj la malfortiĝan sojlon, aŭtomate rondigas supren al potenco de du kaj sekure traktas nulajn aŭ tre malgrandajn parametrojn; kiam la garda bitlarĝo estas nulo, la garda filtrado estas forlasata, kaj kiam la sojlo estas nulo, la aŭtomata duonigo estas malŝaltata.
- `record_hash`, `record_key`: Registru unufojan aliron kaj revenu la nunan frekvencon takson post saturo.
- `record_batch`: Masu registru prehaŝitajn ŝlosilojn; en la intervalo kiu ne aktivigis la malfortiĝan fenestron, sekvas la interkalkulan rapidan vojon.
- `estimate_hash`, `estimate_key`: Demandu la nunan frekvencon takson por unu elemento.
- `estimate_batch`: Masu demandu per interkalkula maniero la frekvencajn taksojn de la superanta prefikso de du tranĉoj.
- `admit_hash`, `admit_key`: Revenu veran, kiam la frekvenco de la kandidato strikte superas tiun de la ekzilita elemento.
- `reset`: Per vektoraj instrukcioj unue duonigu ĉiujn skizajn kalkulilojn, nuligu la gardan filteron kaj duonigu la prov-kalkulilojn.
- `clear`: Nuligu la skizon, la gardan filteron kaj la prov-kalkulilojn.
- `memory_bytes`: Revenu la nombron da bajtoj de amasa memoro okupata de la skizo kaj la garda bufraro.

## Dezajnaj punktetoj

- La frekvenca registro uzas kvar-bitan saturan kalkulilon, kun supera limo fikse dek-kvin, por preventi longdaŭran monopolon de varmaj punktoj kaj konservi tre malgrandan memoran uzecon.
- En ĉiu ok-bajta bloko estas enpakigitaj kvar vicoj da kalkuliloj; unufoja demando kaj ĝisdatigo falas en la saman kaŝmemoran vicon, samtempe eksteren prezentante kontinuan bajtan masivon por koordoni kun la vektora duonigo.
- La garda filtero kaptas ŝlosilojn kun unua apero, evitante ke unufoja skana datumo polvu la ĉefan skizon; ĉe duonigo oni samtempe nuligas ĝin.
- Per defecto la trajto `std` estas ŝaltita por dinamike detekti la vektoran instrukcian arojn; post malsaltado de la defaŭtaj trajtoj, oni refallas al pure sekura skalarvojo, plene kongrua kun sen-norma-biblioteka medio.
