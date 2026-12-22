# s3fifo

En S3-FIFO-mellemlagring i hukommelsen med én tråd, der modvirker skanningsforurening og fakturerer efter byttevægt.

Baseret på S3-FIFO-strukturen med tre køer (small-køen optager engangssekvensskanninger, main-køen bevarer hyppigt anvendte hotte poster, og ghost-køen registrerer sammendrag af poster rykket ud fra small-køen, så genadgang promoveres direkte) opretholdes den samlede byteanvendelse strengt inden for grænsen ved både skrivning og rykning ud. Internt anvendes en enkelt hashindeksering, en invasiv dobbeltkoblet kø og genbrug af slots for at undgå kloning af nøgler og gentagne hashberegninger på de hotte spor.

## Eksempel på brug

```rust
use s3fifo::S3Fifo;

fn main() {
  // Opret et mellemlagring med en grænse på 1000 bytes (small-køen bruger ca. 100 bytes, main-køen ca. 900 bytes).
  let mut cache = S3Fifo::new(1000);

  // Skriv en hot post ind, og øg dens adgangsfrekvens ved hjælp af get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek læser kun værdien uden at øge adgangsfrekvensen.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // En enkelt sekvensskanning udfylder small-køen uden at rykke hotte poster ud fra main-køen.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Reducer budgettet under kørsel; poster, der overskrider det nye budget, rykkes straks ud i henhold til politikken.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Slet poster manuelt, og tøm mellemlagringen.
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

## Beskrivelse af grænsefladen

- `S3Fifo::new`: Opret en mellemlagringsinstance med et angivet maksimalt bytebudget (mindst 1 byte).
- `max_byte` og `used_byte`: Hent den aktuelle budgetgrænse samt det antal bytes, der er i brug.
- `len` og `is_empty`: Hent antallet af aktuelle poster, og kontroller, om mellemlagringen er tom.
- `set_max_byte`: Juster bytebudgettet dynamisk, og ryk straks de poster ud, der overskrider det.
- `get` og `peek`: Læs værdien i mellemlagringen; `get` øger frekvenstællingen, mens `peek` ikke ændrer rykningsstatus.
- `insert`: Skriv eller overskriv en post med den angivne `weight_byte`; hvis en enkelt post overskrider grænsen, slettes den gamle nøgle, og `false` returneres.
- `remove` og `clear`: Fjern en bestemt nøgle, og frigør den tilhørende bytetælling, eller slet alle poster samt ghost-registreringer.

## Afhængigheder

- [ihash](https://crates.io/crates/ihash)
