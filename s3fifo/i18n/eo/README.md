# s3fifo

S3-FIFO unufadena memora bufero kontraŭ skanada poluo, kun fakturado laŭ bajta pezo.

Surbaze de la tri-vica strukturo de S3-FIFO (la small-vico absorbas unufojajn sinsekvajn skanojn, la main-vico konservas oftajn popularajn erojn, kaj la ghost-vico registras resumojn de eroj forpelitaj el small por ebligi rektan promenadon ĉe denova aliro), strikte certigante ke la totala bajta okupado dum skribo kaj forpelado ne superas la limon. Intern ĝi uzas unufojan hashan indicon, invadan duflankan vicaron kaj repovumon de fendoj, evitante ŝlosilklonadojn kaj ripetajn hashkalkulojn sur la popularaj vojoj.

## Ekzemplo de uzo

```rust
use s3fifo::S3Fifo;

fn main() {
  // Kreu buferon kun maksimuma limo de 1000 bajtoj (small-vico ĉirkaŭ 100 bajtoj, main-vico ĉirkaŭ 900 bajtoj).
  let mut cache = S3Fifo::new(1000);

  // Skribu popularan eron kaj altigu ĝian alirfrekvencon per get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek nur legas la valoron kaj ne pliigas la alirfrekvencon.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Unufoja sinsekva skano plenigas la small-vicon, sen forpeli popularajn erojn el main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Dum funkciado reduktu la buĝeton; la superflua kvanto estos tuj forpelita laŭ la politiko.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Forigu erojn aktive kaj malplenigu la buferon.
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

## Interfaca priskribo

- `S3Fifo::new`: Kreas buferan ekzemplon kun donita maksimuma bajta buĝeto (la minimumo estas 1 bajto).
- `max_byte` kaj `used_byte`: Konsultas la nunan buĝetlimon kaj la jam okupitan bajtonombron.
- `len` kaj `is_empty`: Konsultas la nunan nombron da vivantaj eroj kaj la staton ĉu malplena.
- `set_max_byte`: Dinamike ĝustigas la bajtan buĝeton kaj tuj forpelas la superfluajn erojn.
- `get` kaj `peek`: Legas la buferan valoron; `get` pliigas la frekvencan nombrilon, dum `peek` ne ŝanĝas la forpelan staton.
- `insert`: Skribas aŭ supermetas eron laŭ la eksplicite donita `weight_byte`; se unu ero superas la limon, ĝi forigas la malnovan ŝlosilon kaj revenas `false`.
- `remove` kaj `clear`: Forigas specifitan ŝlosilon kaj liberigas la bajtonombrilon, aŭ malplenigas ĉiujn erojn kaj ghost-registrojn.

## Dependoj

- [ihash](https://crates.io/crates/ihash)
