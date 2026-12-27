# heavy_keeper

Kuuma-avainten muistissa pysyvä seuraaja `no_std`-ympäristöjä varten; toteuttaa HeavyKeeperin eksponentiaalisen vaimennusalgoritmin.

Sormenjäljet ja laskurit tallennetaan kiinteän kokoisen SoA-sotkelutauluun; Top-K ylläpidetään rajatun minimikasan avulla, ja kylmien avainten kirjoittaminen ei aiheuta kasan varauksia.

Tukee [fearless_simd](https://crates.io/crates/fearless_simd) -kirjastolla tapahtuvaa erämuotoista vaimennusta ja arviointia; hasilaskentaan käytetään [ihashia](https://crates.io/crates/ihash).

${ ./bench.md }

## Ominaisuudet

- Kiinteä muistinkäyttö: sotkelutaulu tallentaa `fp_li`- ja `count_li`-kentet erikseen; taulun kapasiteetti ja Top-K-muistipaikat määritetään luomisessa
- Eksponentiaalinen vaimennus: kiinteäpisteen taulukoto lasketaan vaimennustodennäköisyydet käännösajassa; sisäinen deterministinen `xorshift64*`-sattorahaus lähde; ei leijavalaskentoa ajonaikana
- Kylmien avainten nollavaraukset: avainbytikopioita varataan vain, kun avain tulee rajatun minimikasan sisään tai korvaa siellä toisen
- Siirrettävä vektoriointi: `fearless_simd` suorittaa erämuotoisen puoli­elinikä­vaimennuksen ja erämuotoisen taajuuksien arvioinnin; kun `std` on poistettu käytöstä, siirrytään automaattisesti skaalatoimintaan
- Turvattomia koodia ei: kirjoitettu puhtaalla turvallisella Rustilla; poikkeavat rajaparametrit viedään automaattisesti rajojen sisälle, ei paniikkia

## Käyttöesimerkki

```rust
use heavy_keeper::HeavyKeeper;

fn main() {
  let mut tracker = HeavyKeeper::with_k(3);

  for _ in 0..50 {
    tracker.record(b"hot:home");
  }
  for _ in 0..30 {
    tracker.record(b"hot:search");
  }
  for _ in 0..15 {
    tracker.record(b"hot:profile");
  }
  for i in 0..200u32 {
    let key = format!("cold:{i}");
    tracker.record(key.as_bytes());
  }

  // Tulosta kiinteä taulukapasiteetti, kasan raja-arvo ja yksittäisen avaimen arvo
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Arvioi etukalkennoitujen hashien joukko erämuodossa
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Tulosta kuuma-avaimet laskevassa järjestyksessä laskumäärän mukaan
  println!("top_li        : {:?}", tracker.top_li());

  // Vaimenna kokonaisuus puoleen ja tyhjennä uudelleenkäyttöä varten
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Rajapinnan kuvaus

- `HeavyKeeper::new(k, width, depth)`: luo seuraajan määrätyn Top-K-rajoituksen, sotkeluleveyden ja rivien määrän kanssa; leveys ja rivit viedään automaattisesti rajojen sisälle, leveys pyöristetään ylöspäin kaksin potenssiin
- `HeavyKeeper::with_k(k)`: luo seuraajan oletuskokoonpanolla, jossa L1-muistissa pysyvä käyttö on valittuna
- `record(key)`: laskee hashin ja kirjaa avaimen esiintymisen, palauttaa nykyisen arvioitun taajuuden
- `record_with_hash(hash, key)`: kirjaa avaimen esiintymisen etukalkennoitulla hashillä; minimikasaa käydään läpi vain, kun avain voi päästä Top-K:iin
- `record_hash(hash)`: päivittää vain sotkelutaulun laskurit, ei koske Top-K-kasaa
- `estimate(key)`: palauttaa avaimen nykyisen arvioitun taajuuden
- `estimate_hash(hash)`: palauttaa arvioitun taajuuden etukalkennetun hashin perusteella
- `estimate_batch(hash_li, out)`: vektori-erämääräinen hashien taajuuksien arviointi yhteisen etuliittuen sisällä
- `decay_all()`: `fearless_simd` siirtää sotkeluiden ja Top-K:n laskurit kokonaan oikealle puoleen ja poistaa nollatut kohdat
- `decay_all_scalar()`: skaalavastine kokonaisvaimennukseen puoleen; tarkoitettu vastavertailua varten
- `top_li()`: palauttaa kuuma-avaimet ja laskurimäärät laskevassa järjestyksessä arvioitun taajuuden mukaan
- `min_top_count()`: palauttaa täyden minimikasan pienimmän laskun; palauttaa nollan, jos kasa ei ole täynnä tai raja on nolla
- `clear()`: tyhjentää sotkelutaulun, Top-K:n ja satunnaislukupalkin
- `memory_bytes()`: palauttaa sotkelutaulun ja Top-K-muistipaikkojen kiinteän tavukapasiteetin; ei sisällä säilytetyissä kuuma-avaimissa olevia muuttuvapituuksisia tavuja
