# s3fifo

Yksisäieinen, skannauskontaminaatiota kestävä S3-FIVO-välimuisti, joka veloittaa tavupainon perusteella.

Rakentuu S3-FIVO:n kolmen jonon rakenteeseen (small-jono ottaa vastaan kertaluontoiset sekvenssiskannaukset, main-jono säilyttää korkeataajuuksiset kuumat kohdat, ghost-jono tallentaa small-jonosta poistettujen kohtien tiivistelmät mahdollistaen suoran promotionin uudelleenkäytöllä) ja ylläpitää kirjoitusten ja poistojen aikana tiukasti kokonaistavukäytön rajan sisällä. Sisäisesti käyttää yhtä hash-indeksiä, invasiivista kaksisuuntaista jonoa ja slottien uudelleenkäyttöä välttääkseen avainkloonien ja toistuvien hash-laskujen syntymisen kuumilla poluilla.

## Käyttöesimerkki

```rust
use s3fifo::S3Fifo;

fn main() {
  // Luo välimuisti, jonka enimmäiskoko on 1000 tavua (small-jono n. 100 tavua, main-jono n. 900 tavua).
  let mut cache = S3Fifo::new(1000);

  // Kirjoita kuuma kohta ja lisää käyttötaajuutta get-menetelmällä.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek lukee vain arvon eikä lisää käyttötaajuutta.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Yksi sekvenssiskannaus täyttää small-jonon ilman että main-jonon kuumat kohdat poistetaan.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Pienennä budjettia ajonaikaisesti; ylittävä osa poistetaan välittömästi sovelletun käytännön mukaisesti.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Poista kohteet aktiivisesti ja tyhjennä välimuisti.
  let removed = cache.remove(&3);
  println!("removed key 3: {removed:?}");
  cache.clear();
  println!(
    "after clear -> empty: {}, used_byte: {}",
    cache.is_empty(),
    cache.used_byte()
  );
}
```

## Rajapinnan kuvaus

- `S3Fifo::new`: luo välimuisti-instanssin, jonka enimmäistavubudjetti on määritetty (alimmas 1 tavu).
- `max_byte` ja `used_byte`: tarkista nykyinen budjetin yläraja ja käytettyjen tavujen määrä.
- `len` ja `is_empty`: tarkista elossa olevien kohteiden määrä ja tyhjyydentila.
- `set_max_byte`: säädä tavubudjettia dynaamisesti ja poista välittömästi rajan ylittävät kohteet.
- `get` ja `peek`: lue välimuistin arvo; `get` kasvattaa käyttötaajuuksilaskentaa, `peek` ei muuta poistotilaa.
- `insert`: kirjoita tai korvaa kohde eksplisiittisellä `weight_byte`-arvolla; jos yksittäinen kohde ylittää rajan, poista vanha avain ja palauta `false`.
- `remove` ja `clear`: poista määritetty avain ja vapauta tavulaskenta, tai tyhjennä kaikki kohteet ja ghost-tallenteet.

## Riippuvuudet

- [ihash](https://crates.io/crates/ihash)
