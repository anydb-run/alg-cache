# heavy_keeper

Ein sporar for varme nøklar i fastbunde minne for `no_std`-miljø, som implementerer HeavyKeeper-algoritmen for eksponentielt forfall.

Lagrar fingeravtrykk og teljingar i ei SoA-bøttetabell med fast storleik, og held orden på Top-K med ein avgrensa minste-haug; kalde nøklar blir skrivne med null haugtilordning.

Støttar akselerert masseforfall og masseestimering via [fearless_simd](https://crates.io/crates/fearless_simd), og bruker [ihash](https://crates.io/crates/ihash) til hashberekning.

${ ./bench.md }

## Eigenskaper

- Fast minnebruk: Bøttetabellen lagrar `fp_li` og `count_li` separat, og tabellkapasiteten og Top-K-plassane blir fastsette ved oppretting
- Eksponentielt forfall: Forfallsannsynet blir rekna ut med ei fastkomma oppslagstabell under kompilering, med ei innebygd deterministisk `xorshift64*`-pseudotilfeldigheitskjelde, og utan flyttaloperasjonar under køyring
- Nulltilordning for kalde nøklar: Berre når ein nøkkel kjem inn i eller erstattar ein post i den avgrensa minste-haugen, blir ein kopi av nøkkelbytea tilordna
- Portabel vektorisering: Utfører masseforfall med halveringstid og massefrekvensestimering via `fearless_simd`; når `std` er slått av, går han automatisk over til skalar implementering
- Null usikker kode: Skrive i rein, trygg Rust; parameterar ved unntaksgrenser blir automatisk avgrensa, utan å utløyse panikk

## Brukardøme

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

  // Skriv ut fast tabellkapasitet, haugterskel og estimert verdi for éin nøkkel
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Estimer ein gruppe førehandsrekna hashar i massevis
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Skriv ut varme nøklar i fallande rekkjefølgje etter teljeverdien
  println!("top_li        : {:?}", tracker.top_li());

  // Heilskapleg halveringstid, og tøm og gjenbruk
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Grensesnittskildring

- `HeavyKeeper::new(k, width, depth)`: Opprettar ein sporar med den oppgjevne Top-K-grensa, bøttebreidda og talet på rekkjer; breidda og talet på rekkjer blir automatisk avgrensa, og breidda blir avrunda oppover til ein potens av to
- `HeavyKeeper::with_k(k)`: Opprettar ein sporar med standard L1-residenskonfigurasjon
- `record(key)`: Reknar ut hashen og registrerer éin forekomst av nøkkelen, og returnerer den gjeldande estimerte frekvensen
- `record_with_hash(hash, key)`: Registrerer nøkkelforekomsten med ein førehandsrekna hash, og tilgår berre minste-haugen når nøkkelen kan kome inn i Top-K
- `record_hash(hash)`: Oppdaterer berre bøtteteljingane, utan å røre Top-K-haugen
- `estimate(key)`: Returnerer den gjeldande estimerte frekvensen for nøkkelen
- `estimate_hash(hash)`: Returnerer estimert frekvens basert på den førehandsrekna hashen
- `estimate_batch(hash_li, out)`: Vektoriserer masseestimering av hashfrekvensar innanfor eit felles prefiksområde
- `decay_all()`: Flyttar bøtteteljingane og Top-K-teljingane heilskapleg ein plass til høgre for å halvere dei med `fearless_simd`, og fjernar postar som blir null
- `decay_all_scalar()`: Skalar referanseimplementering av heilskapleg halveringstid, brukt til samanlikning og validering
- `top_li()`: Returnerer eit snitt av varme nøklar i fallande rekkjefølgje etter estimert frekvens, saman med teljingane
- `min_top_count()`: Returnerer den minste teljinga i ein full minste-haug; returnerer null når haugen ikkje er full eller grensa er null
- `clear()`: Tømmer bøttetabellen, Top-K og tilstanden til tilfeldigheitskjelda
- `memory_bytes()`: Returnerer den faste bytekapasiteten til bøttetabellen og Top-K-plassane, utan det variabelt lange byteinnhaldet for varme nøklar som allereie er reserverte
