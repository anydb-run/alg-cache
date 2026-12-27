# heavy_keeper

Minnesresiderande spårare för varma nycklar i `no_std`-miljöer, implementerar HeavyKeepers exponentiella dämpningsalgoritm.

Lagrar fingeravtryck och räknare i en SoA-buckettabell med fast storlek, i kombination med en begränsad minnhög för att underhålla Top-K; kalla nyckelskrivningar ger noll högtilldelningar.

Stödjer accelerering av batch-dämpning och batch-uppskattning via [fearless_simd](https://crates.io/crates/fearless_simd); hashberäkning använder [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Funktioner

- Fast minnesanvändning: buckettabellen lagrar `fp_li` och `count_li` åtskilt; tabellkapacitet och Top-K-platser bestäms vid skapandet
- Exponentiell dämpning: fixpunkt-tabellslag vid kompilationstid beräknar dämpningssannolikhet; inbyggd deterministisk `xorshift64*`-pseudotillfällighetskälla; inga flyttalsoperationer vid körning
- Nolltilldelning för kalla nycklar: nyckelbyteskopian tilldelas enbart när en nyckel går in i eller ersätter i den begränsade minnhögen
- Portabel vektorisering: utför batch halvlivsdämpning och batch frekvensuppskattning via `fearless_simd`; backar automatiskt av till skalarimplementation när `std` är inaktiverad
- Noll osäker kod: skriven i ren säker Rust; parameter utanför gränsen kläms automatiskt in; ingen panic utlöses

## Användningsexempel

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

  // Skriv ut fast tabellkapacitet, högsöbel och uppskattat värde för enskild nyckel
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Batch-uppskatta en uppsättning förberäknade hashes
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Skriv ut varma nycklar i avtagande ordning efter räknarvärde
  println!("top_li        : {:?}", tracker.top_li());

  // Utför global halvlivsdämpning och rensa för återanvändning
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Gränssnittsbeskrivning

- `HeavyKeeper::new(k, width, depth)`: Skapar en spårare med angiven Top-K-gräns, bucketbredd och radantal; bredd och radantal kläms automatiskt in, bredd avrundas uppåt till en potens av två
- `HeavyKeeper::with_k(k)`: Skapar en spårare med standard L1-residerande konfiguration
- `record(key)`: Beräknar hash och registrerar en nyckelförekomst, returnerar aktuell uppskattad frekvens
- `record_with_hash(hash, key)`: Registrerar nyckelförekomst med förberäknad hash; minnhögen åtkommes enbart om nyckeln kan hamna i Top-K
- `record_hash(hash)`: Uppdaterar enbart buckettabellens räknare, rör inte Top-K-högen
- `estimate(key)`: Returnerar nyckelns aktuella uppskattade frekvens
- `estimate_hash(hash)`: Returnerar uppskattad frekvens baserad på förberäknad hash
- `estimate_batch(hash_li, out)`: Vektoriserad batch-uppskattning av hashfrekvenser inom gemensamt prefixområde
- `decay_all()`: Använder `fearless_simd` för att halva alla bucket- och Top-K-räknare genom högerskift, tar bort nollställda poster
- `decay_all_scalar()`: Skalarreferensimplementation av global halvlivsdämpning, används för jämförande verifiering
- `top_li()`: Returnerar en skiva av varma nycklar med räknare, sorterade efter uppskattad frekvens i avtagande ordning
- `min_top_count()`: Returnerar den minsta räknaren i den fyllda minnhögen; returnerar noll om högen inte är full eller om gränsen är noll
- `clear()`: Rensar buckettabellen, Top-K och pseudotillfällighetskällans tillstånd
- `memory_bytes()`: Returnerar den fasta bytekapaciteten för buckettabellen och Top-K-platser, exklusive de variabellängds bytesinnehåll för bevarade varma nycklar
