# tinylfu

TinyLFU filter za ulazak temeljen na učestalosti s konstantnom memorijom, zasnovan na Count-Min nacrta, gatekeeper Bloomovu filteru i periodičnom pobojanom opadanju, presreće promet jednokratnog skeniranja uz iznimno nisku potrošnju memorije i poboljšava stopu pogotka keša.

Podržava rad u okruženju bez standardne biblioteke; poboje opadanje i poništavanje ubrzavaju se vektorskim naredbama putem [fearless_simd](https://crates.io/crates/fearless_simd), početni hash ključeva osigurava [ihash](https://crates.io/crates/ihash), bez ijednog nesigurnog koda.

${ ./bench.md }

## Demonstracija korištenja

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inicijaliziraj filter za otprilike 1024 aktivna elementa.
  let mut filter = TinyLfu::new(1024);

  // Zabilježi vruće ključeve više puta, a hladne ključeve samo jednom.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Upitaj procjenu učestalosti pojedinog elementa.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Prihvati samo ako procjena učestalosti kandidata strogo nadmašuje procjenu izbačenog elementa.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Batchno bilježenje i batchni upit prehashiranih ključeva.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Vektorskim naredbama poboji nacrt i poništi gatekeeper filter.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Opis sučelja

- `TinyLfu::new`: automatski izvodi širinu nacrta, širinu gatekeeper bitova i prag pobojanja prema očekivanoj veličini skupa vrućih ključeva.
- `TinyLfu::with_params`: eksplicitno specificira širinu nacrta, širinu gatekeeper bitova i prag opadanja, automatski zaokružuje prema gore na potenciju broja dva i sigurno obrađuje nulte ili iznimno male parametre; ako je širina gatekeeper bitova nula, gatekeeper filtriranje se preskače, a ako je prag nula, automatsko poboje se onemogućava.
- `record_hash`, `record_key`: bilježe pojedinačni pristup i vraćaju trenutnu procjenu učestalosti nakon zasićenja.
- `record_batch`: batchno bilježi prehashirane ključeve, koristeći prepleteni brzi put u segmentima koji ne aktiviraju prozor opadanja.
- `estimate_hash`, `estimate_key`: upituju trenutnu procjenu učestalosti pojedinog elementa.
- `estimate_batch`: batchno upituje procjenu učestalosti preklapajućeg prefiksa dvaju segmenata prepletenim načinom.
- `admit_hash`, `admit_key`: vraćaju istinito ako procjena učestalosti kandidata strogo nadmašuje procjenu izbačenog elementa.
- `reset`: vektorskim naredbama poboje sve brojače nacrta, poništi gatekeeper filter i poboje brojku uzorkovanja.
- `clear`: poništi nacrt, gatekeeper filter i brojku uzorkovanja.
- `memory_bytes`: vraća broj bajtova heap memorije koje zauzimaju buferi nacrta i gatekeepera.

## Ključne točke dizajna

- Brojanje učestalosti koristi četvorbitne zasićene brojače s gornjom granicom fiksnom na petnaest, sprječavajući dugotrajnu dominaciju vrućih ključeva i održavajući iznimno malu potrošnju memorije.
- Unutar svakog osmobajtovog bloka pakiraju se četiri retka brojača, tako da pojedinačni upit i ažuriranje padaju u isti red keša, uz istovremeni izlazni prikaz kao kontinuirani bajtni niz radi suradnje s vektorskim pobojanjem.
- Gatekeeper filter presreće ključeve prilikom prvog pojave, sprječavajući da podaci jednokratnog skeniranja onesvijeste glavni nacrt, a pri pobojanju se istodobno poništava.
- Značajka `std` uključena je po zadanoj radi dinamičke detekcije vektorskog skupa naredbi; nakon isključivanja zadanog značajki, sustav se vraća na potpuno sigurnu skalarnu putanju, potpuno kompatibilnu s okruženjem bez standardne biblioteke.
