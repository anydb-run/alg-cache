# s3fifo

Bajt-alapú súlyozású, szkennelési szennyezéssel szemben ellenálló S3-FIFO egyszálú memóriatároló.

Az S3-FIFO háromsoros struktúráján alapul (a small sor elnyeli az egyszeri szekvenciális szkenneléseket, a main sor megőrzi a gyakran használt népszerű bejegyzéseket, a ghost sor pedig a small sorból kiszorított bejegyzések összefoglaló adatait őrzi, hogy az újbóli hozzáférés esetén közvetlenül előléptethetők legyenek), miközben az íráskor és a kiszorításkor szigorúan fenntartja, hogy a teljes elfoglalt bájtmennyiség ne lépje túl a határt. Belsőleg egyszeres hash-indexelést, behatoló kétpólusú sort és réshasználatot alkalmaz, így elkerülhető a népszerű útvonalakon a kulcsok klónozása és a hash-számítások ismétlődése.

## Használati példa

```rust
use s3fifo::S3Fifo;

fn main() {
  // Hozzunk létre egy legfeljebb 1000 bájtos tárolót (a small sor körülbelül 100, a main sor pedig körülbelül 900 bájtot foglal).
  let mut cache = S3Fifo::new(1000);

  // Írjunk be népszerű bejegyzéseket, majd a get segítségével növeljük hozzáférési gyakoriságukat.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // A peek csak az értéket olvassa el, és nem növeli a hozzáférési gyakoriságot.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Egyetlen szekvenciális szkennelés feltölti a small sort, de nem szorítja ki a main sorban lévő népszerű bejegyzéseket.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Időszakosan csökkenthető a futás közbeni keret; a túllépő részeket a stratégia szerint azonnal kiszorítjuk.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Aktívan töröljünk bejegyzéseket, majd ürítsük ki a tárolót.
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

## Felületi ismertető

- `S3Fifo::new`: létrehoz egy, a megadott maximális bájtkeretű tárolópéldányt (az alsó határ 1 bájt).
- `max_byte` és `used_byte`: lekérdezik a jelenlegi keret felső határát, illetve az elfoglalt bájtok számát.
- `len` és `is_empty`: lekérdezik a jelenleg létező bejegyzések számát, illetve azt, hogy a tároló üres-e.
- `set_max_byte`: dinamikusan módosítja a bájtkeretet, és azonnal kiszorítja a túllépő bejegyzéseket.
- `get` és `peek`: elolvassák a tárolt értéket; a `get` növeli a gyakorisági számlálót, míg a `peek` nem változtatja meg a kiszorítási állapotot.
- `insert`: a megadott `weight_byte` alapján ír be vagy ír felül egy bejegyzést; ha egyetlen bejegyzés túllépi a határt, törli a régi kulcsot, és `false` értéket ad vissza.
- `remove` és `clear`: eltávolítják a megadott kulcsot, és felszabadítják az általa elfoglalt bájtokat, illetve kiürítik az összes bejegyzést és ghost-nyilvántartást.

## Függőségek

- [ihash](https://crates.io/crates/ihash)
