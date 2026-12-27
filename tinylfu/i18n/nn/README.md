# tinylfu

Eit TinyLFU-frekvensinnslattingfilter med konstant minnebruk, basert på ein count-min-skisse, eit gatekeeper-Bloom-filter og periodisk halveringsdemping, som med svært låg minneoverhead blokkerer éin-gong-scan-trafikk og aukar cachetreffsatsen.

Støttar kjøring utan standardbibliotek; halveringsdemping og nullstilling er akselererte med vektorinstruksjonar frå [fearless_simd](https://crates.io/crates/fearless_simd), rå nøkkelsjå handterast av [ihash](https://crates.io/crates/ihash), med null ustrygg kode heile vegen.

${ ./bench.md }

## Bruksdemonstrasjon

```rust
use tinylfu::TinyLfu;

fn main() {
  // Initialiser filteret med omtrent 1024 aktive element.
  let mut filter = TinyLfu::new(1024);

  // Registrer varme nøklar fleire gonger, kalde nøklar ein gong.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Hent frekensestimatet for eitt enkelt element.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Lat tilgang berre dersom kandidatfrekvensen er strengt høgare enn det utgåande elementet.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Massevisse registreringar og massevisse hendingar av forhånds-sjådde nøklar.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Halvhalv skissen og tøm gatekeeper-filteret med vektorinstruksjonar.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Grensesnitt

- `TinyLfu::new`: Utleier automatisk skissebreidde, gatekeeper-bitbreidde og halveringsterskel ut frå forventa skala av varme nøklar.
- `TinyLfu::with_params`: Angi skissebreidde, gatekeeper-bitbreidde og dempingsterskel eksplisitt; rundar automatisk opp til nærmaste potens av to og handterer null- og svært små verdiar trygt. Når gatekeeper-bitbreidda er null, blir gatekeeper-filteringa hoppa over, og når terskelen er null, slåst automatisk halvering av.
- `record_hash`, `record_key`: Registrer éin enkeltvisse og returner det aktuelle frekensestimatet etter metting.
- `record_batch`: Massevisse registrering av forhånds-sjådde nøklar; går gjennom interlaga snøgglei i intervall der dempingsvindauget ikkje er utløyst.
- `estimate_hash`, `estimate_key`: Hent det aktuelle frekensestimatet for eitt enkelt element.
- `estimate_batch`: Massevisse hendingar av frekensestimat for den overlagrande førekomsten i to slishar, med interlaga prosessering.
- `admit_hash`, `admit_key`: Returnerer sann dersom kandidatfrekvensen er strengt høgare enn det utgåande elementet.
- `reset`: Halvhalver skissetaljarane, nullstiller gatekeeper-filteret og halvhalver prøveteljinga med vektorinstruksjonar.
- `clear`: Nullstiller skisse, gatekeeper-filter og prøveteljing.
- `memory_bytes`: Returner talet på heapp-minnbyte skissen og gatekeeper-bufrene opptek.

## Designpunkt

- Frekensestalining gjer bruk av firebits mette taljarar med fast øvre grense på femten, for å hindre at varmpunkt-nøklar dominerer over tid og halde minnebruken svært låg.
- Fire rekkjedar taljarar er pakka inn i kvar åttebyte-blokk, slik at enkeltvisse hending og oppdatering fell innanfor éin kasselinje, medan eksternt framstår som ein samanhengande bytearray for å samvirke med vektorhalvering.
- Gatekeeper-filteret fangar nøklar ved første opptreden og hindrar at éin-gong-scan-data forureinar hovudskissen; nullstilles samstundes ved halvering.
- `std`-egenskapen er på per standard for å dynamisk påvise vektorinstruksjonssett; når standardegenskapane er slått av, fell ein tilbake til ein rein sikker skalarvei, med fullstendig kompatibilitet i miljø utan standardbibliotek.
