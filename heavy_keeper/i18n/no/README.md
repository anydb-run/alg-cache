# heavy_keeper

En hotnøkkel-sporer med fast minne for `no_std`-miljøer, med implementering av HeavyKeepers eksponentielle nedbudsalgoritme.

Lagrer fingeravtrykk og tellinger i en SoA-buckettabell med fast størrelse, og vedlikeholder Top-K med en begrenset minste-haug. Kalde nøkler skrives med null haugallokering.

Støtter akselerert massenedbuds- og masseestimering via [fearless_simd](https://crates.io/crates/fearless_simd). Hashberegning bruker [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Funksjoner

- Fast minnebruk: Buckettabellen lagrer `fp_li` og `count_li` separat. Tabellkapasitet og Top-K-plasser fastsettes ved opprettelse
- Eksponentielt nedbud: Nedbudssannsynlighet beregnes ved kompileringstid med fastkomma-opp­slagsbord. Innebygd deterministisk `xorshift64*` pseudotilfeldighetskilde. Ingen flyttall under kjøring
- Nullallokering for kalde nøkler: Nøkkelbytekopier allokeres kun når en nøkkel legges til eller erstatter en post i den begrensede minste-haugen
- Porterbar vektorisering: Masse-nedbud med halveringstid og massefrekvensestimering utføres via `fearless_simd`. Automatisk tilbakefall til skalar implementering når `std` er deaktivert
- Ingen usikker kode: Skrevet i rent sikker Rust. Unntaksgrenseverdier klemmes automatisk. Utløser ikke panikk

## Brukseksempel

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

  // Skriver ut fast tabellkapasitet, haugterskel og estimert verdi per nøkkel
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Masseestimering av en gruppe forhåndsregnede hashverdier
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Skriver ut hotnøgler i synkende rekkefølge etter tellingsverdi
  println!("top_li        : {:?}", tracker.top_li());

  // Generell halveringstid og tømme for gjenbruk
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Grensesnittbeskrivelse

- `HeavyKeeper::new(k, width, depth)`: Oppretter en sporer med angitt Top-K-tak, bucketbredde og antall rader. Bredde og antall rader klemmes automatisk; bredden avrundes opp til nærmeste potens av to
- `HeavyKeeper::with_k(k)`: Oppretter en sporer med standard L1-residenskonfigurasjon
- `record(key)`: Beregner hash og registrerer én forekomst av nøkkelen. Returnerer den gjeldende estimerte frekvensen
- `record_with_hash(hash, key)`: Registrerer nøkkelforekomst med forhåndsregnet hash. Tilgang til minste-haugen skjer kun hvis nøkkelen kan havne i Top-K
- `record_hash(hash)`: Oppdaterer kun buckettellingene. Berører ikke Top-K-haugen
- `estimate(key)`: Returnerer den gjeldende estimerte frekvensen for nøkkelen
- `estimate_hash(hash)`: Returnerer estimert frekvens basert på forhåndsregnet hash
- `estimate_batch(hash_li, out)`: Vektorisert masseestimering av hashfrekvenser innenfor et felles prefiksområde
- `decay_all()`: Bruker `fearless_simd` til å halvere buckettellingene og Top-K-tellingene ved hel-høyreskifting, og fjerner postene som er nullstilt
- `decay_all_scalar()`: Skalar referanseimplementering av generell halveringstid, brukt til sammenligning og validering
- `top_li()`: Returnerer et utsnitt av hotnøgler og tilhørende tellinger, sortert i synkende rekkefølge etter estimert frekvens
- `min_top_count()`: Returnerer den minste tellingen i en full minste-haug. Returnerer null hvis haugen ikke er full eller hvis taket er null
- `clear()`: Tømmer buckettabellen, Top-K og tilstanden til tilfeldighetsgeneratoren
- `memory_bytes()`: Returnerer den faste bytekapasiteten for buckettabellen og Top-K-plassene, eksklusive de variabelt lange byteene for reserverte hotnøgler
