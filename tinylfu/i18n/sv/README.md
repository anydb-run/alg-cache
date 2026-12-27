# tinylfu

Minneskonstant TinyLFU-frekvensadmittansfilter baserat på Count-Min-skiss, gatekeeper-Bloom-filter och periodisk halv-utdöende, som blockerar enskild skanningstrafik med extremt låg minnesöverhead och ökar cacheträffsatsningen.

Stödjer körning i miljöer utan standardbibliotek. Halv-utdöende och nollställning accelereras med vektorinstruktioner från [fearless_simd](https://crates.io/crates/fearless_simd), rå nyckelhaschning tillhandahålls av [ihash](https://crates.io/crates/ihash), och hela koden är fri från osäker kod.

${ ./bench.md }

## Användningsexempel

```rust
use tinylfu::TinyLfu;

fn main() {
  // Initiera filtret för cirka 1024 aktiva poster.
  let mut filter = TinyLfu::new(1024);

  // Registrera en het nyckel flertal gånger och en kall nyckel en gång.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Hämta frekvensuppskattning för en enskild post.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Admittera endast om kandidatens frekvens är strikt högre än den utslutna postens.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Batchregistrering och batchfråga för förhaschade nycklar.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Halvera skissen med vektorinstruktioner och rensa gatekeeper-filtern.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Gränssnittsspecifikation

- `TinyLfu::new`: Avser automatiskt skissbredd, gatekeeper-bitbredd och halvtröskel baserat på förväntad storlek på den heta nyckelsamlingen.
- `TinyLfu::with_params`: Anger explicit skissbredd, gatekeeper-bitbredd och utdöendetrsöskel. Avrundar automatiskt uppåt till en tvåpotens och hanterar säkert nollvärden eller extremt små parametrar. Vid gatekeeper-bitbredd noll hoppas gatekeeper-filterningen över, och vid tröskel noll stängs automatisk halvning av.
- `record_hash` och `record_key`: Registrerar en enskild åtkomst och returnerar den mättade nuvarande frekvensuppskattningen.
- `record_batch`: Batchregistrerar förhaschade nycklar. I intervall där utdöndefönstret inte utlösts, används interlaced snabbspår.
- `estimate_hash` och `estimate_key`: Hämtar nuvarande frekvensuppskattning för en enskild post.
- `estimate_batch`: Hämtar frekvensuppskattningar interlaced för överlappade prefix mellan två skivor.
- `admit_hash` och `admit_key`: Returnerar sant om kandidatens frekvens är strikt högre än den utslutna postens.
- `reset`: Använder vektorinstruktioner för att halvera skissräknarna enhetligt, nollställa gatekeeper-filtern och halvera urvalsräknaren.
- `clear`: Nollställer skissen, gatekeeper-filtern och urvalsräknaren.
- `memory_bytes`: Returnerar antalet heapbytes som skissen och gatekeeper-buffrarna upptar.

## Designpunkter

- Frekvensräknarna använder fyrbits mättade räknare med en fast övre gräns på femton, vilket förhindrar att heta nycklar dominerar långsiktigt och håller minnesfoten extremt liten.
- Varje åtta-bytesblock packar fyra rader av räknare, så att en enskild fråga och uppdatering faller in i samma cachrad, samtidigt som en sammanhängande byte-array exponeras externt för att stödja vektorbaserad halvning.
- Gatekeeper-filtern intercepterar nycklar som visas för första gången, vilket förhindrar att engångsskanningdata förorenar huvudskissen. Nollställs synkront vid halvning.
- `std`-egenskapen är aktiverad som standard för dynamisk upptäckt av vektorinstruktionsuppsättningar. Vid avaktivering av standardegenskaperna faller koden tillbaka till en ren säker skalarpass, med fullständig kompatibilitet med miljöer utan standardbibliotek.
