# tinylfu

Vakiomuistinen TinyLFU-taajuusvalintasuodatin, joka perustuu count-min-sketsiin, gatekeeper-Bloom-suodattimeen ja jaksottaiseen puolitusvaimennukseen, estää kertaskannaustrafiikin erittäin pienellä muistipainolla ja parantaa välimuistin osumataajuutta.

Tukee toimintaa ilman standardikirjastoa. Puolitusvaimennus ja nollaus tehostetaan [fearless_simd](https://crates.io/crates/fearless_simd) -vektorikomennoilla, avainten alkuperäinen hajautus [ihash](https://crates.io/crates/ihash) -kirjastolla, eikä toteutuksessa ole epävarmaa koodia lainkaan.

${ ./bench.md }

## Käyttöesimerkki

```rust
use tinylfu::TinyLfu;

fn main() {
  // Alusta suodatin noin 1024 aktiivisen kohteen perusteella.
  let mut filter = TinyLfu::new(1024);

  // Tallenna kuumat avaimet useita kertoja ja kylmät avaimet kerran.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Kysy yhden kohteen taajuusarvio.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Hyväksy vain, jos ehdokkaan taajuus on tarkasti suurempi kuin hylättävän kohteen.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Tallenna ja kysy esihajautettuja avaimia erittäin.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Puolita sketsi vektorikomennoilla ja tyhjennä gatekeeper-suodatin.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Rajapinon kuvaus

- `TinyLfu::new`: Derivoi automaattisesti sketsin leveyden, gatekeeperin bittileveyden ja puolitusrajan odotetun kuumien avainten määrän perusteella.
- `TinyLfu::with_params`: Määritä eksplisiittisesti sketsin leveys, gatekeeperin bittileveys ja vaimennusraja. Arvot pyöristetään automaattisesti ylöspäin lähimpään kaksoskaatuun, ja nollat sekä erittäin pienet parametrit käsitellään turvallisesti. Jos gatekeeperin bittileveys on nolla, gatekeeper-suodatus ohitetaan; jos raja on nolla, automaattinen puolitus poistetaan käytöstä.
- `record_hash`, `record_key`: Tallenna yksittäinen pääsy ja palauta kyllästynyt nykyinen taajuusarvio.
- `record_batch`: Tallenna esihajautettuja avaimia erittäin; vuorottelutyyppinen nopea polku käytetään, kun vaimennusikkunaa ei ole laajennettu.
- `estimate_hash`, `estimate_key`: Kysy yhden kohteen nykyinen taajuusarvio.
- `estimate_batch`: Kysy kahden viilen päällekkäisen etuosan taajuusarvioita vuorottelutyyppisesti erittäin.
- `admit_hash`, `admit_key`: Palauta tosi, kun ehdokkaan taajuus on tarkasti suurempi kuin hylättävän kohteen.
- `reset`: Puolita sketsin laskurit vektorikomennoilla, nollaa gatekeeper-suodatin ja puolita otosluettu.
- `clear`: Nollaa sketsi, gatekeeper-suodatin ja otosluettu.
- `memory_bytes`: Palauta sketsin ja gatekeeperin puskurin kukuljaksen muistin tavumäärän.

## Suunnittelun keskeiset seikat

- Taajuuslaskenta käyttää nelibitisiä kyllästymislaskureita, ylärajana on kiinteästi viisitoista, jotta kuuma avain ei hallitsisi pitkäaikaista ja muistin käyttö pysyisi minimaalisena.
- Jokaiseen kahdeksan tavun lohkoon pakataan neljä riviä laskureita, jolloin yksittäinen kysely ja päivitys mahtuvat yhteen välimuistiriviin. Ulospäin esitetään jatkuva tavutaulo vektoripuolittamisen tueksi.
- Gatekeeper-suodatin estää ensi kerralla esiintyvät avaimet, jotta kertaskannausdataa ei saastuta pääsketsiä; puolittaessa se nollataan samanaikaisesti.
- Oletuksena `std`-ominaisuus on käytössä vektorikomentojoukon dynaamiseksi tunnistamiseksi. Kun oletusominaisuudet suljetaan, palataan puhtaasti turvalliselle skaalapolulle, ja yhteensopivuus standardikirjasto-vapaaseen ympäristöön on täysi.
