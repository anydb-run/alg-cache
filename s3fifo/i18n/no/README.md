# s3fifo

Skanningsforurensningsbeskyttet S3-FIFO-minnebuffer for én tråd med bytevektbasert fakturering.

Basert på S3-FIFOs trekøstruktur (small-køen absorberer engangssekvensskanninger, main-køen beholder hyppig brukte populære poster, og ghost-køen lagrer sammendrag av poster som er fordrevet fra small, for å muliggjøre direkte forfremmelse ved ny tilgang), opprettholdes den totale bytebruken strengt innenfor grensen ved innsetting og fordrivelse. Internt brukes én hashindeks, en invasiv dobbeltkoblet kø og gjenbruk av plasser, slik at nøkkelkloning og gjentatte hashberegninger på de mest brukte veiene unngås.

## Brukseksempel

```rust
use s3fifo::S3Fifo;

fn main() {
  // Opprett en buffer med øvre grense på 1000 byte (small-køen ca. 100 byte, main-køen ca. 900 byte).
  let mut cache = S3Fifo::new(1000);

  // Skriv inn populære poster og øk tilgangsfrekvensen via get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek leser bare verdien og øker ikke tilgangsfrekvensen.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Én sekvensiell skanning fyller small-køen og fordriver ikke populære poster i main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Reduser budsjettet under kjøring; overskytende poster fordrives umiddelbart etter policyen.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Slett poster aktivt og tøm bufferen.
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

## Grensesnittbeskrivelse

- `S3Fifo::new`: Oppretter en bufferinstans med angitt maksimalt bytebudsjett (nedre grense 1 byte).
- `max_byte` og `used_byte`: Henter gjeldende øvre budsjettgrense og antall brukte byte.
- `len` og `is_empty`: Henter antall levende poster og tomhetsstatus.
- `set_max_byte`: Justerer bytebudsjettet dynamisk og fordriver umiddelbart poster som overskrider grensen.
- `get` og `peek`: Leser bufferverdier; `get` øker frekvenstellingen, `peek` endrer ikke fordrivelsesstatusen.
- `insert`: Skriver eller overskriver poster med eksplisitt `weight_byte`; når én post overskrider grensen, slettes den gamle nøkkelen og `false` returneres.
- `remove` og `clear`: Fjerner angitt nøkkel og frigjør bytetellingen, eller tømmer alle poster og ghost-poster.

## Avhengigheter

- [ihash](https://crates.io/crates/ihash)
