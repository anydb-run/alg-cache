# size_lru

Kahorruarje e objekteve me gjatësi të ndryshueshme sipas buxhetit në baitë. LHD, bazuar në intervalin e fundit të aksesimit dhe historikun e goditjeve, prioritet i jep eliminimit të elementeve me numër më të ulët të goditjeve të pritura për bait.

Ruajtja e objekteve mund ta përdorë atë për të kahorruar metadatat ose fragmentet e nxehta. Çelësi i kahorrit duhet të përmbajë versionin e objektit dhe pozicionin e fragmentit, për të shmangur leximin e përmbajtjes së vjetër pas një shkrimi mbivendësues.

## Përdorimi

Kodi i plotë i ekzekutueshëm mund të shihet te [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Para eliminimit mund të lexohet vlera që do të hiqet
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Eliminohet key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // Më pas shkruani një tjetër për të shkaktuar eliminimin
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parametrat e madhësisë

`size` i `set` tregon numrin e baitëve që zë vetë vlera. Kështja shton automatikisht një kosto fikse `ENTRY_OVERHEAD` (96 baitë) për çdo regjistrim dhe e përfshin atë në buxhet.

Një regjistrim i vetëm, së bashku me koston e shtuar, nuk shkruhet nëse tejkalon buxhetin. Nëse ky çelës ekziston tashmë, regjistrimi i vjetër hiqet dhe aktivizohet kthimi.

Presupozita kufizon vetëm shifrën totale të shënuar të hyrjeve. Hapësira e rezervuar e anësorit, tabelat statistike dhe ndarjet e pa shpallura të shtyllës ndikojnë në zënë faktike të memorisë. Kur ekzasinizon objekt të mëdhenj, mund të arkivohet sipas shfaritve për të shmangur shkurtimin e gjatësisë që e tejkalon gamën `u32`.

## Kthyrjet e evikimit

`OnRm` aktivizohet para fshesjes ose evikimit; vlera që do të hiqet mund të lexohet me `cache.peek(key)`. Kthyrja merr vetëm referencë të vetëm leximi te ekzasinja dhe nuk mund të modifikojë gjendjen e saj. Shkrimi mbulues që bihet në kapacitet nuk aktivizon kthyrjen.

Nëse nuk nevojitet kthyrje, përdorni `Lhd::new(max)`; kthyrja e parazgjedhur `NoOnRm` nuk kryen veprim shtesë.

## Interfasi

- `Lhd::new(max)`: Krijon një ekzasinjë me presupozitë të dhënë në bajte.
- `Lhd::with_on_rm(max, on_rm)`: Krijon një ekzasinjë me kthyrje heqjeje.
- `get(&mut self, key)`: Lexon vlerën dhe përditëson statistikat e goditjeve.
- `peek(&self, key)`: Lexon vlerën pa i përditësuar statistikat e goditjeve.
- `set(&mut self, key, val, size)`: Shkruan ose përditëson një hyrje; kur tejkalohet presupozita, evikon.
- `rm(&mut self, key)`: Hiq sipas kthesë.
- `size(&self)`、`max(&self)`、`set_max(&mut self, max)`、`len(&self)`、`is_empty(&self)`: Shfaq ose rregullo dinamikisht buxhetin e bajteve (kur tkurret, evikon menjëherë sipas LHD dhe aktivizon `OnRm`); shfaq numrin e hyrjeve dhe nëse është bosh。
- `MemProbe`、`SysMemProbe`、`AdaptiveCfg`、`AdaptiveBudget`: Kampionim i memorisë së lirë ndër platforma (Linux kombinion cgroup v2 dhe `/proc/meminfo`; macOS lexon `host_statistics64`) si dhe kontrollues i kapacitetit adaptiv me kufizim sipas dhe poshtë, shpërndarje të barabartë të shfaritjeve dhe histeresë anti-tremberi。
- `SizeLru`: Interfas i përgjithshëm i keshit; `Lhd` dhe `NoCache` e implementojnë të dy。
- `NoCache`: Kesh i inoperativ; mund të përdoret në kod të xhenërik për të çaktivizuar keshin ose si bazë。
- `ENTRY_OVERHEAD`: Kostanti i mjetimit fiksë për çdo regjistër。

## Dizajni

- Metadatat e nxehta ndahen nga ngarkesa e ftohtë. Gjatë evikimit me kampionim, skanohet vetëm vjalla e metadateve (16 bajte për hyrje), duke ulur rëniet e rreshtave të keshit。
- Indeksi paktizon hash-in 32-bëshe dhe slotin 32-bëshe në një `u64`; çelësi ruhet vetëm në ngarkesë, duke shmangur klonimin e përsëritur. Eksplorimi linear i kombinuar me fshirje me zhvendosje prapa, pa akumullim varriash.
- Ngarkesa ruan vlerën e hash-it të çelësit; eliminimi dhe zhvendosja e elementeve të fundit nuk kërkojnë skanimin e ri të rrugëve të objekteve.
- Në nisjen e ftohtë përdoret një tabelë e përbashkët e dendësisë vetëm për lexim. Për çdo klasë moshe, alokohen sipas nevojës vijat e goditjeve, eliminimeve dhe dendësisë. Zbutja periodike trajton vetëm klasat e aktivizuara.
- Për buferat e vegjël, kalohen elementet kandidate; për buferat e mëdhenj, merren mostra rastësore, duke krahasuar deri në 256 elemente. Kur haset dendësi zero, procesi mund të ndalet. Kur zgjerohet një element ekzistues, ai hiqet fillimisht nga bashkësia e kandidateve për të shmangur eliminimin e menjëhershëm.

## Kompleksiteti

Kur distribucioni i hash-it është i barabartë dhe gjatësia e çelësit është e fiksuar, koha e pritur për kërkim dhe heqje është O(1). Një shkruarje heq e elemente nga keşhu, me kohë të pritur mesatare të amortizuar O(1 + e). Për çelës të gjatë duhet marrë parasysh edhe kostoja e hash-it dhe krahasimit; thirrjet e kthyera, shkatërruesit dhe përditësimet e periodike të statistikave gjithashtu ndikojnë në vonesën e një operacioni të vetëm.

Matja e matricave të vazhdueshme dhe e treguesve është në proporcion me numrin historik maksimal të elementeve; kapaciteti ruhet edhe pas heqjes. Çdo matricë statistikash zë 16 KiB; kur gjithë janë të aktivizuara, çdo instancë zë gjithsej 672 KiB.

Varet nga [fastrand](https://crates.io/crates/fastrand) për fiksimin, [ihash](https://crates.io/crates/ihash) për llogaritjen e hash-it.

## Sfondi

Në vitin 1966, László Bélády propozoi strategjinë optimale të heqjes nga keşhu MIN/OPT: të hiqet elementi që do të kërkohet më vonë në të ardhme. Kjo strategji kërkon parashikimin e kërkesave të ardhshme dhe nuk mund të implementohet direkt.

Në vitin 2018, Nathan Beckmann dhe etj. publikuan në NSDI punën [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), duke modeluar heqjen nga keşhu si problem optimizimi për maksimizimin e numrit të goditjeve me memorie fikse; vlerëson numrin e pritur të goditjeve bazuar në aksesin historik, pastaj e pjesëton me madhësinë e elementit për të marrë densitetin e goditjeve, sipas të cilit përcaktohet elementi për t'u hequr.
