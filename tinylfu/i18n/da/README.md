# tinylfu

Et TinyLFU-frekvensadgangsfilter med konstant hukommelsesforbrug, baseret på count-min-skøn, watchman-Bloom-filter og periodisk halveringsdæmpning, der ved ekstremt lav hukommelsesudgift blokerer engangsskantrafik og øger cache-træffefrekvensen.

Understøber kørsel i no_std-miljøer, hvor halveringsdæmpning og nulstilling accelereres med vektorinstruktioner fra [fearless_simd](https://crates.io/crates/fearless_simd), rå nøglehashing leveres af [ihash](https://crates.io/crates/ihash), og hele løsningen er fri for usikker kode.

${ ./bench.md }

## Demo

```rust
use tinylfu::TinyLfu;

fn main() {
  // Initialiser filteret med ca. 1024 aktive elementer.
  let mut filter = TinyLfu::new(1024);

  // Registrer varme nøgler flere gange og kolde nøgler én gang.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Forespørg frekvensestimaten for ét element.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Adm kun, hvis kandidatens frekvens er strengt højere end det fortrængtes.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Registrer og forespørg forhåndshashede nøgler i bulk.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Halver skønnet med vektorinstruktioner og nulstil watchman-filteret.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Grænseflade

- `TinyLfu::new`: Afleder automatisk skøn-bredde, watchman-bitbredde og halveringstærskel ud fra den forventede varmnøgleskal.
- `TinyLfu::with_params`: Angiver eksplicit skøn-bredde, watchman-bitbredde og dæmpningstærskel, og runder automatisk op til nærmeste potens af to samt håndterer nul- og meget små parametre sikkert; hvis watchman-bitbredden er nul, udelades watchman-filteret, og hvis tærsklen er nul, deaktiveres automatisk halvering.
- `record_hash`, `record_key`: Registrerer et enkelt visit og returnerer den mættede aktuelle frekvensestimat.
- `record_batch`: Registrerer forhåndshashede nøgler i bulk; i intervaller uden udløst dæmpningsvindue benyttes interlækket hurtigspor.
- `estimate_hash`, `estimate_key`: Forespørger den aktuelle frekvensestimat for ét element.
- `estimate_batch`: Forespørger frekvensestimater for de to slices' fælles prefix på interlækket vis i bulk.
- `admit_hash`, `admit_key`: Returnerer sand, hvis kandidatens frekvens er strengt højere end det fortrængtes.
- `reset`: Halverer skønnes tallere samlet med vektorinstruktioner, nulstiller watchman-filteret og halverer stikprøvetælleren.
- `clear`: Nulstiller skøn, watchman-filter og stikprøvetæller.
- `memory_bytes`: Returnerer antal heapbytes optaget af skøn- og watchmanbuffere.

## Designhovedpunkter

- Frekvenstællere bruger 4-bits mættede tallere med fast øvre grænse på 15 for at forhindre, at varmenøgler monopoliserer på lang sigt, samtidig med at hukommelsesfodaftrykket holdes minimalt.
- Hver 8-byteblok pakker fire rækker af tallere. Enkelte forespørgsler og opdateringer lander i samme cache-linje, mens den ydre repræsentation er en kontinuerte byte-arrays for at understøtte vektorhalvering.
- Watchman-filteret blokerer nøgler ved første optræden for at undgå, at engangsskanndata forurener hovedskønnet, og nulstilles synkront ved halvering.
- Standarden aktiverer `std`-egenskaben for at dynamisk detektere vektorinstruktionssæt. Når standardegenskaberne deaktiveres, bruges en ren sikker skalarbane, fuldt kompatibel med no_std-miljøer.
