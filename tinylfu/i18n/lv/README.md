# tinylfu

TinyLFU frekvences piekļuves filtrs ar nemainīgu atmiņas patēriņu, balstīts uz skaitīšanas minimālās eskizas, sardznieka Bluma filtru un periodisku puses samazināšanas attūkošanos, bloķē vienkāršas skenēšanas datu plūsmu ar ļoti zemu atmiņas izmaksām un uzlabo kešatmiņas trāpīšanas rādītāju.

Atbalsta darbību vides, kurās nav standarta bibliotēkas. Puses samazināšanas attūkošanos un nulles iestatīšanu paātrina [fearless_simd](https://crates.io/crates/fearless_simd) vektoru komandas, sākotnējo atslēgu hēša aprēķinu nodrošina [ihash](https://crates.io/crates/ihash), un visā procesā nav neviena neaizsargāta koda fragmenta.

${ ./bench.md }

## Lietošanas demonstrācija

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inicializēt filtru ar aptuveni 1024 aktīviem elementiem.
  let mut filter = TinyLfu::new(1024);

  // Reģistrēt karstās atslēgas vairākas reizes, aukstās atslēgas vienu reizi.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Vaicāt viena elementa frekvences aplēsu.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Pieļaut tikai tad, ja kandidāta frekvence ir strikti augstāka par izstumto elementu.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Masveida reģistrēšana un masveida vaicāšana iepriekš hēšotām atslēgām.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Ar vektoru komandām samazināt eskizu uz pusi un iztīrīt sardznieka filtru.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Interfeisa apraksts

- `TinyLfu::new`: automātiski nosaka eskizas platumu, sardznieka bitu platumu un samazināšanas slieksni, ņemot vērā gaidāmo karsto atslēgu skaitu.
- `TinyLfu::with_params`: skaidri norāda eskizas platumu, sardznieka bitu platumu un attūkošanas slieksni; automātiski noapaļo uz augšu tuvākajam diva pakāpē un droši apstrādā nulles vai ļoti mazas vērtības; ja sardznieka bitu platums ir nulle, sardznieka filtrēšana tiek izlaista, ja slieksnis ir nulle, automātiskā samazināšana uz pusi tiek izslēgta.
- `record_hash`, `record_key`: reģistrē vienu piekļuvi un atgriež pašreizējo frekvences aplēsu pēc piesātinājuma.
- `record_batch`: masveida reģistrācija iepriekš hēšotām atslēgām; intervālos, kur nav aktivizēts attūkošanas logs, izmanto sapīto ātro ceļu.
- `estimate_hash`, `estimate_key`: vaicā viena elementa pašreizējo frekvences aplēsu.
- `estimate_batch`: masveida vaicāšana divu šķēlenu pārklājošās priekšpuses frekvences aplēsām sapītajā kārtībā.
- `admit_hash`, `admit_key`: atgriež patiesu, ja kandidāta frekvence ir strikti augstāka par izstumto elementu.
- `reset`: izmantojot vektoru komandas, vienoti samazina eskizas skaitītājus uz pusi, iestata sardznieka filtru nullei un samazina izlases skaitītāju uz pusi.
- `clear`: iestata eskizu, sardznieka filtru un izlases skaitītāju nullei.
- `memory_bytes`: atgriež eskizas un sardznieka bufera aizņemto kaudes atmiņas bajtu skaitu.

## Dizaina galvenie punkti

- Frekvences skaitīšanai izmanto 4 bitu piesātinātos skaitītājus ar fiksētu augšējo robežu 15, kas novērš karsto atslēgu ilgtermiņa monopolizāciju un nodrošina minimālu atmiņas lietojumu.
- Katrā 8 bajtu blokā iepakotas četras skaitītāju rindas; viens vaicājums un atjauninājums ietilpst vienā kešatmiņas rindā, vienlaikus no ārpuses parādot nepārtrauktu bajtu masīvu vektoru samazināšanas atbalstam.
- Sardznieka filtrs bloķē pirmo reizi parādījušās atslēgas, novēršot vienreizējās skenēšanas datu piesārņošanu galvenajā eskizā; samazināšanas laikā to sinhroni iestata nullei.
- Pēc noklusējuma ir iespējota `std` funkcija dinamiskai vektoru komandu kopas noteikšanai; izslēdzot noklusējuma funkcijas, sistēma pārslēdzas uz tīru drošu skalāro ceļu, pilnībā saderīgu ar vide bez standarta bibliotēkas.
