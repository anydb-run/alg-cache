# tinylfu

En TinyLFU-frekvensadgangsfilter med konstant minnebruk, basert på count-min-sketch, vakt-Bloom-filter og periodisk halveringsdemping, som med svært lavt minneforbruk fanger opp enkeltgangerscanningstrafikk og øker cache-treffprosenten.

Støtter kjøring i miljøer uten standardbibliotek. Halveringsdemping og nullstilling akselereres med vektorinstruksjoner fra [fearless_simd](https://crates.io/crates/fearless_simd), mens opprinnelig nøkkelhash leveres av [ihash](https://crates.io/crates/ihash). Helt uten usikker kode.

${ ./bench.md }

## Brukseksempel

```rust
use tinylfu::TinyLfu;

fn main() {
  // Initialiser filteret for omtrent 1024 aktive poster.
  let mut filter = TinyLfu::new(1024);

  // Registrer varme nøkler flere ganger og kalde nøkler én gang.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Spør etter frekvensestimatet for én enkelt post.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Tillat adgang bare når den foreslåtte frekvensen er strengt høyere enn frekvensen til posten som skal forlates.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Registrer og spør etter forhåndshashede nøkler i partier.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Halver sketchen med vektorinstruksjoner og tøm vaktfilteret.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Grensesnitt

- `TinyLfu::new`: Utleder automatisk sketchbredde, vaktfilterbitbredde og halveringsterskel ut fra den forventede størrelsen på varme nøkler.
- `TinyLfu::with_params`: Eksplisitt angivelse av sketchbredde, vaktfilterbitbredde og dempingsterskel. Verdiene avrundes automatisk opp til neste potens av to og håndteres sikkert ved null eller svært små parametere. Hvis vaktfilterbitbredden er null, utelates vaktfilteret. Hvis terskelen er null, stenges automatisk halvering av.
- `record_hash` og `record_key`: Registrerer én enkelt tilgang og returnerer det mettede gjeldende frekvensestimatet.
- `record_batch`: Registrerer forhåndshashede nøkler i partier og bruker en interlevert hurtigsti i intervaller der det ikke utløses noe dempingsvindue.
- `estimate_hash` og `estimate_key`: Spør etter det gjeldende frekvensestimatet for én enkelt post.
- `estimate_batch`: Spør interlevert etter frekvensestimatene for overlappende prefikser i to snitt.
- `admit_hash` og `admit_key`: Returnerer sant når den foreslåtte frekvensen er strengt høyere enn frekvensen til posten som skal forlates.
- `reset`: Halverer alle tellerne i sketchen med vektorinstruksjoner, nullstiller vaktfilteret og halverer samplingsantallet.
- `clear`: Nullstiller sketchen, vaktfilteret og samplingsantallet.
- `memory_bytes`: Returnerer antallet heap-byte som brukes av sketch- og vaktfilterbufferene.

## Sentrale designvalg

- Frekvenstellingene bruker firebiters mettede tellere med fast øvre grense på femten, slik at populære nøkler ikke dominerer over tid, samtidig som minnebruken holdes svært lav.
- Fire tellerrader pakkes i hver åttebyteblokk, slik at ett enkelt spørrings- eller oppdateringstreff lander i samme cache-linje. Samtidig presenteres dataene som en sammenhengende bytearray for å støtte halvering med vektorinstruksjoner.
- Vaktfilteret fanger opp nøkler som vises for første gang, slik at data fra enkeltgangerscanning ikke forurenser hovedsketchen. Vaktfilteret nullstilles samtidig under halvering.
- Standardfunksjonen `std` er aktivert som standard for å oppdage vektorinstruksjonssettet dynamisk. Når standardfunksjonen deaktiveres, går løsningen over til en ren, sikker skalærsti som er fullt kompatibel med miljøer uten standardbibliotek.
