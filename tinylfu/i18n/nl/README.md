# tinylfu

Een TinyLFU-frequentietoetingsfilter met constant geheugen, gebaseerd op een Count-Min Sketch, een gatekeeper-Bloomfilter en periodieke halveringsafval, die eenmalig scantraffic blokkeert bij uiterst lage geheugenbelasting en de cache-trefferkans verhoogt.

Ondersteunt uitvoering in een omgeving zonder standaardbibliotheek; halveringsafval en wissen worden versneld via SIMD-instructies van [fearless_simd](https://crates.io/crates/fearless_simd), de oorspronkelijke sleutelhashing wordt aangeleverd door [ihash](https://crates.io/crates/ihash), volledig zonder onveilige code.

${ ./bench.md }

## Gebruiksdemo

```rust
use tinylfu::TinyLfu;

fn main() {
  // Initialiser het filter op circa 1024 actieve items.
  let mut filter = TinyLfu::new(1024);

  // Meerdere malen een warme sleutel registreren, een koude sleutel eenmaal registreren.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // De frequentieschatting van één item opvragen.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Toelaten alleen wanneer de kandidaatfrequentie strikt hoger is dan die van het uitgesloten item.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Batchregistratie en batchopvraging van vooraf gehashte sleutels.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // De schicht halveren via SIMD-instructies en de gatekeeperfilter wissen.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Interfacebeschrijving

- `TinyLfu::new`: leidt de schichtbreedte, de gatekeeper-bitsbreedte en de halveringsempel automatisch af op basis van de verwachte omvang van warme sleutels.
- `TinyLfu::with_params`: expliciet de schichtbreedte, gatekeeper-bitsbreedte en afvaldrempel opgeven; wordt automatisch omhoog afgerond tot een macht van twee met veilige afhandeling van nulwaarden of extreem kleine parameters; bij een gatekeeper-bitsbreedte van nul wordt gatekeeperfiltering overgeslagen, bij een drempel van nul wordt automatische halvering uitgeschakeld.
- `record_hash`, `record_key`: registreert een enkele toegang en retourneert de huidige verzadigde frequentieschatting.
- `record_batch`: batchregistratie van vooraf gehashte sleutels; binnen intervallen die het afvalvenster niet activeren, wordt de geïnterleefde snelpad gebruikt.
- `estimate_hash`, `estimate_key`: vraagt de huidige frequentieschatting van één item op.
- `estimate_batch`: vraagt de frequentieschatting van de overlappende prefixen van twee slices in batch op, met geïnterleefde verwerking.
- `admit_hash`, `admit_key`: geeft true terug wanneer de kandidaatfrequentie strikt hoger is dan die van het uitgesloten item.
- `reset`: halveert de schichttellers uniform via SIMD-instructies, wist de gatekeeperfilter en halveert de stalenrekening.
- `clear`: wist de schicht, de gatekeeperfilter en de stalenrekening.
- `memory_bytes`: retourneert het aantal heap-geheugenbytes dat door de schicht- en gatekeeperbuffers wordt bezet.

## Ontwerpkeuzes

- De frequentietelling gebruikt 4-bits verzadigde tellers met een vast maximum van vijftien, waardoor hete sleutels niet structureel monopoliseren en de geheugenvoetafdruk minimaal blijft.
- Elk 8-byte blok bevat vier verzadigde tellers; een enkele opvraag of update past binnen één cache-rij, terwijl naar buiten een continue byte-array wordt gepresenteerd voor SIMD-halvering.
- De gatekeeperfilter vangt sleutels bij eerste verschijning af, zodat eenmalig scant data de hoofdschicht niet verontreinigt; bij halvering wordt de filter gelijktijdig gewist.
- Standaard is het `std`-feature ingeschakeld om SIMD-instructiesets dynamisch te detecteren; wanneer de standaardfeatures zijn uitgeschakeld, wordt teruggevallen op een puur veilige scalarpad, volledig compatibel met omgevingen zonder standaardbibliotheek.
