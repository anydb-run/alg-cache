# size_lru

Vaihtelevanpituisten objektien välimuistiin tallentaminen tavuubudjetin perusteella. LHD suosii poistettavaksi niitä tietueita, joiden odotettu osumamäärä tavua kohden on pienempi, viimeisimpien käyttövälien ja historiallisten osumien perusteella.

Objekttallennus voi käyttää sitä metatietojen tai kuumien sirpaleiden välimuistiin. Välimuistin avaimen tulee sisältää objektin versio ja sirpaleen sijainti, jotta päällekirjoituksen jälkeen ei luettaisi vanhaa sisältöä.

## Käyttö

Täydellinen, ajokelpoinen koodi löytyy osoitteesta [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Ennen poistamista voidaan lukea poistettava arvo
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Poistetaan key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // Kirjoita vielä yksi tietue poistamisen laukaisemiseksi
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Kokoparametrit

`set`-funktion `size` ilmaisee arvon itsensä käyttämien tavujen määrän. Välimuisti lisää automaattisesti kuhunkin tietueeseen vakiohakumenon `ENTRY_OVERHEAD` (96 tavua) ja laskee sen budjettiin.

Jos yksittäinen tietue hakumenoineen ylittää budjetin, sitä ei kirjoiteta. Jos avain on jo olemassa, vanha tietue poistetaan ja takaisinkutsu laukaistaan.

Budjetti rajoittaa ainoastaan tietueiden kirjattua kokonaismäärää. Säiliön varaama tila, tilastotaulukot ja ilmoittamattomat kekomuistin allokoinnit vaikuttavat todelliseen muistikulutukseen. Suuria objekteja välimuistiin tallennettaessa kustannukset voidaan laskea sirpaleittain, jotta yli `u32`-alueen yltäviä pituuksia ei katkaista.

## Poistamisen takaisinkutsu

`OnRm` laukeaa ennen poistamista tai poistamista, ja juuri poistettava arvo voidaan lukea komennolla `cache.peek(key)`. Takaisinkutsu saa vain vain-lukuoikeudellisen viittauksen välimuistiin eikä voi muuttaa välimuistin tilaa. Budjettiin mahtuva päällekirjoitus ei laukaise takaisinkutsua.

Jos takaisinkutsua ei tarvita, käytä `Lhd::new(max)`. Oletustakaisinkutsu `NoOnRm` ei tee mitään ylimääräistä.

## Rajapinnat

- `Lhd::new(max)`: Luo välimuisti määritetyllä tavuubudjetilla.
- `Lhd::with_on_rm(max, on_rm)`: Luo välimuisti, jossa on poistamisen takaisinkutsu.
- `get(&mut self, key)`: Lue arvo ja päivitä osumatilastot.
- `peek(&self, key)`: Lue arvo päivittämättä osumatilastoja.
- `set(&mut self, key, val, size)`: Kirjoita tai päivitä tietue; poista kohteita, jos budjetti ylittyy.
- `rm(&mut self, key)`: Poista avaimen perusteella.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Tarkastele tai säädä dynaamisesti tavuubudjettia (kavennettaessa LHD poistaa välittömästi kohteita ja laukaisee `OnRm`-takaisinkutsun), tarkastele tietueiden määrää ja sitä, onko välimuisti tyhjä.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Alustojenvälinen vapaan muistin näytteistys (Linux käyttää yhdistelmänä cgroup v2:ta ja `/proc/meminfo`-tietoa, macOS lukee `host_statistics64`-tietoa) sekä mukautuva budjetin ohjain, jossa on ylä- ja alarajojen rajoitus, sirpaleiden tasajako ja hystereesivaimennus.
- `SizeLru`: Yleinen välimuistirajapinta, jonka sekä `Lhd` että `NoCache` toteuttavat.
- `NoCache`: No-op-välimuisti, jolla välimuistin voi poistaa käytöstä yleisessä koodissa tai käyttää vertailukohtana.
- `ENTRY_OVERHEAD`: Vakio, joka ilmaisee kunkin tietueen kiinteän hakumenon.

## Suunnittelu

- Kuumat metatiedot ja kylmä sisältöosa erotetaan toisistaan. Näytteistävän poiston yhteydessä skannataan vain 16 tavun mittaisia metatietotaulukon alkioita, mikä vähentää välimuistirivien osumatta jäämistä.
- Indeksi pakkaa 32-bittisen hajautusarvon ja 32-bittisen lokeron yhteen `u64`-arvoon. Avain tallennetaan vain sisältöosaan, jolloin vältetään tarpeeton kloonaus. Lineaarinen luotaus ja taaksepäin siirtävä poisto; hautakiviä ei kerry.
- Sisältöosa tallentaa avaimen hajautusarvon, joten poistettaessa tai siirrettäessä viimeistä tietuetta objektin polkua ei tarvitse skannata uudelleen.
- Kylmäkäynnistyksessä jaetaan vain-lukuoikeudellinen tiheystaulukko. Kullekin ikäluokalle varataan tarpeen mukaan osuma-, poisto- ja tiheystaulukot. Jaksollinen vaimennus käsittelee vain käytössä olevat luokat.
- Pienissä välimuisteissa käydään ehdokkaat läpi, suurissa välimuisteissa otetaan satunnaisia näytteitä ja verrataan enintään 256 tietuetta. Nollatiheyden kohdalla tarkastelu voidaan lopettaa. Kun olemassa olevaa tietuetta laajennetaan, se siirretään ensin pois ehdokasjoukosta, jotta sitä ei poistettaisi välittömästi.

## Monimutkaisuus

Kun hajautus on tasainen ja avainten pituus vakio, haun ja poiston odotusarvoinen aika on O(1). Kun yksi kirjoitus poistaa e tietuetta, odotusarvoinen tasoitettu aika on O(1 + e). Pitkien avainten tapauksessa myös hajautuksen ja vertailun kustannukset on otettava huomioon; takaisinkutsut, destruktorit ja jaksolliset tilastopäivitykset vaikuttavat myös yksittäisen operaation viiveeseen.

Jatkuvat taulukot ja indeksi vievät muistia suhteessa historialliseen huipputietuemäärään; kapasiteetti säilytetään poistojen jälkeen. Jokainen tilastotaulukko vie 16 KiB, joten kaikkien ollessa käytössä kukin instanssi vie yhteensä 672 KiB.

Riippuvuuksina ovat näytteistykseen [fastrand](https://crates.io/crates/fastrand) ja hajautusarvon laskentaan [ihash](https://crates.io/crates/ihash).

## Tausta

Vuonna 1966 László Bélády esitti optimaalisen välimuistinpoistopolitiikan MIN/OPT: poistetaan se tietue, jota käytetään kaikkein myöhempänä tulevaisuudessa. Strategia edellyttää tulevien pyyntöjen ennakkotietoa, eikä sitä voida toteuttaa suoraan.

Vuonna 2018 Nathan Beckmann ja muut julkaisivat NSDI-tapahtumassa artikkelin [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), jossa välimuistin poistaminen mallinnettiin optimointiongelmana, jossa kiinteällä muistimäärällä pyritään maksimoimaan osumien määrä. Historiallisten käyttötapojen perusteella arvioidaan odotettu osumamäärä, joka jaetaan tietueen koolla osumatiheyden saamiseksi. Tämän tiheyden perusteella valitaan poistettava kohde.
