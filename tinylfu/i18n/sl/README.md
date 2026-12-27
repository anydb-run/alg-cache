# tinylfu

Filtrer za sprejem po pogostnosti TinyLFU s stalno porabo pomnilnika, ki temelji na skici Count-Min, gatekeeper Bloomovem filtru in periodičnem zmanjševanju za polovico; pri izjemno nizki porabi pomnilnika ujamira enkratni promet in poveča zadetkovnost predpomnilnika.

Podpira delovanje v okoljih brez standardne knjižnice. Zmanjševanje za polovico in ponastavitev na ničlo pospešujejo vektorski ukazi [fearless_simd](https://crates.io/crates/fearless_simd); surove krmenske kljuke zagotavlja [ihash](https://crates.io/crates/ihash). V celotni kodi ni nobenega nevarnega (unsafe) dela.

${ ./bench.md }

## Demo uporabe

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inicializacija filtra za približno 1024 aktivnih elementov.
  let mut filter = TinyLfu::new(1024);

  // Večkrat zabeleži tople kljuke, enkrat hladne.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Poizvedba o oceni pogostnosti posameznega elementa.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Sprejem samo, če je pogostnost kandidata strogo višja od odstranjenega elementa.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Skupno beleženje in skupna poizvedba predhashiranih kljuke.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Zmanjšanje skice za polovico z vektorskimi ukazi in izpraznitev gatekeeper filtra.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Opis vmesnika

- `TinyLfu::new`: samodejno izpelje širino skice, širino bitov gatekeeperja in prag zmanjševanja za polovico glede na pričakovano število topleh kljuke.
- `TinyLfu::with_params`: eksplicitno določi širino skice, širino bitov gatekeeperja in prag zmanjševanja; samodejno zaokroži navzgor na potenco števila 2 in varno obravnava ničelne ali izjemno majhne parametre; če je širina bitov gatekeeperja enaka nič, se preskoči gatekeeper filtriranje; če je prag enaka nič, se izklopi samodejno zmanjševanje za polovico.
- `record_hash`, `record_key`: zabeleži en dostop in vrne trenutno oceno pogostnosti po nasičenju.
- `record_batch`: skupno beleženje predhashiranih kljuke; v razponih, kjer ni sproženo okno zmanjševanja, uporabi prepleteno hitro pot.
- `estimate_hash`, `estimate_key`: poizvedba o trenutni oceni pogostnosti posameznega elementa.
- `estimate_batch`: v prepletenem načinu skupna poizvedba o ocenah pogostnosti prekrivajoče predpone dveh rezin.
- `admit_hash`, `admit_key`: vrne resnično, če je pogostnost kandidata strogo višja od odstranjenega elementa.
- `reset`: z vektorskimi ukazi enotno zmanjša števalce skice za polovico, ponastavi gatekeeper filter na ničlo in zmanjša števec vzorčenja za polovico.
- `clear`: ponastavi skico, gatekeeper filter in števec vzorčenja na ničlo.
- `memory_bytes`: vrne število bajtov prostorskega pomnilnika, zasedenega s skico in gatekeeper podporno.

## Ključne oblikovne točke

- Pogostostno štetje uporablja štiribične nasičene števalce z zgornjo mejo, fiksno določeno na petnajst, da prepreči dolgoročno prevlado toplotnih kljuke in ohrani izjemno majhno porabo pomnilnika.
- V vsakem bloku osem bajtov je zapakiranih štiri vrstice števalcev; ena poizvedba in ena posodobitev se znotraj iste pomnilniške vrstice izvedeta, hkrati pa se navzven ponuja zvezna bajtna podpora za vektorsko zmanjševanje za polovico.
- Gatekeeper filter ujamira kljuke, ki se pojavijo prvič, da enkratno pregledovanje podatkov ne onesnaži glavne skice; ob zmanjševanju za polovico se ga hkrati ponastavi na ničlo.
- Privzeto je vklopljena lastnost `std` za dinamično zaznavanje vektorskih naborov ukazov; ko so privzete lastnosti izključene, se preklopi na čisto varno skalarno pot, ki je v celoti združljiva s okolji brez standardne knjižnice.
