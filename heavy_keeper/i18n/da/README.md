# heavy_keeper

En hot key-sporer med fast lagerplads til `no_std`-miljøer, der implementerer HeavyKeepers eksponentielt nedfaldsalgoritme.

Fingeraftryk og tællinger lagres i en SoA-buckettabel med fast størrelse, mens en begrænset min-heap opretholder Top-K. Kolde keys skrives med nul-heap-allokering.

Understøtter batchnedfald og batchestimering accelereret via [fearless_simd](https://crates.io/crates/fearless_simd). Hashberegning foregår med [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Funktioner

- Fast lagerforbrug: Buckettabellen lagrer `fp_li` og `count_li` separat; tabelkapacitet og Top-K-pladser fastlægges ved oprettelsen.
- Eksponentielt nedfald: Nedfaldssandsynligheden beregnes ved kompilering via fastpunktsopslagsbord. Indbygget deterministisk `xorshift64*`-pseudotilfældighedsgenerator; ingen flydende-komma-operationer under kørsel.
- Nul-allokering af kolde keys: Der allokeres kun en kopi af key-bytterne, når en key føjes til eller erstattes i den begrænsede min-heap.
- Portabel vektorisering: Batchhalvering og batchfrekvensestimering udføres via `fearless_simd`. Når `std` er deaktiveret, falder det automatisk tilbage på en skalær implementering.
- Ingen usikker kode: Skrevet udelukkende i sikker Rust. Parametre ved undtagelsesgrænser begrænses automatisk, og der udløses ingen panik.

## Brugsdemo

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

  // Udskriv tabelkapacitet, heap-tærskel og estimeret værdi for en enkelt key
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Estimer batchvist en gruppe forudberegnede hashes
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Udskriv hot keys i faldende rækkefølge efter tællingsværdi
  println!("top_li        : {:?}", tracker.top_li());

  // Udfør samlet halvering og ryd til genbrug
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Grænsefladebeskrivelse

- `HeavyKeeper::new(k, width, depth)`: Opretter en sporer med den angivne Top-K-grænse, bucketbredde og antal rækker; bredde og antal rækker begrænses automatisk, og bredden afrundes opad til en potens af to.
- `HeavyKeeper::with_k(k)`: Opretter en sporer med standardkonfiguration for L1-residens.
- `record(key)`: Beregner hashen og registrerer én forekomst af keyen; returnerer den aktuelle estimerede frekvens.
- `record_with_hash(hash, key)`: Registrerer en forekomst af keyen med en forudberegnet hash; min-heap'en tilgås kun, hvis keyen muligvis kommer med i Top-K.
- `record_hash(hash)`: Opdaterer kun tællingerne i buckettabellen uden at påvirke Top-K-heap'en.
- `estimate(key)`: Returnerer keyens aktuelle estimerede frekvens.
- `estimate_hash(hash)`: Returnerer den estimerede frekvens baseret på en forudberegnet hash.
- `estimate_batch(hash_li, out)`: Vektoriseret batchestimering af hashfrekvenser inden for et fælles præfiksområde.
- `decay_all()`: Halverer samtlige bucket- og Top-K-tællinger via `fearless_simd` (højreflytning) og fjerner posteringer, der er nulstillet.
- `decay_all_scalar()`: Skalær referenceimplementering af den samlede halvering, bruges til sammenligningsvalidering.
- `top_li()`: Returnerer et slice af hot keys og deres tællinger, sorteret i faldende rækkefølge efter estimeret frekvens.
- `min_top_count()`: Returnerer den mindste tælling i en fuld min-heap; returnerer nul, hvis heap'en ikke er fuld, eller hvis grænsen er nul.
- `clear()`: Rydder buckettabellen, Top-K og pseudotilfældighedsgeneratorens tilstand.
- `memory_bytes()`: Returnerer den faste bytekapacitet for buckettabellen og Top-K-pladserne, eksklusivt det variable byteindhold for reserverede hot keys.
