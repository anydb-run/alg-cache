# size_lru

Cacher variable objektbaserede objekt baseret på et budget i bytes. LHD prioriterer at fjerne de poster, der har det laveste forventede antal hits pr. byte, baseret på de seneste adgangsinterverv og historiske hitdata.

Objektgemme kan bruge den til at buffre metadata eller populære shards. Cachenøglen skal indeholde objektets version og shardplacering, så gamle indhold ikke læses efter en overskrivning.

## Brug

Se den fuldstændige, kørbare kode i [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Værdien kan læses, før den fjernes
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Fjerner key={key} val={val}");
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

  // Skriv en post til, så en fjernelse udløses
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Størrelsesparametre

`size` i `set` angiver antallet af bytes, som selve værdien optager. Cachen tilføjer automatisk en fast overhead på `ENTRY_OVERHEAD` (96 bytes) til hver post og medregner den i budgettet.

Hvis en enkelt post med overhead overstiger budgettet, bliver den ikke skrevet. Hvis nøglen allerede findes, fjernes den gamle post, og en callback udløses.

Budgettet begrænser kun den samlede posterregistrover. Reserveret plads i beholderen, statistiktabeller og ikke-deklarerede heap-allokeringer påvirker det faktiske hukommelsesforbrug. Ved buffring af store objekter kan opkrævningen baseres på shards, så længder uden for `u32`-intervallet ikke afkortes.

## Fjernelsescallback

`OnRm` udløses, før en post slettes eller fjernes, og man kan læse den værdi, der snart fjernes, via `cache.peek(key)`. Callbackben får kun en read-only-reference til cachen og kan ikke ændre dens tilstand. Overskrivninger, der stadig kan rummes, udløser ikke en callback.

Hvis der ikke er behov for en callback, skal du bruge `Lhd::new(max)`. Standardcallbackben `NoOnRm` udfører ingen yderligere handlinger.

## Grænseflader

- `Lhd::new(max)`: Opret en cache med det angivne bytebudget.
- `Lhd::with_on_rm(max, on_rm)`: Opret en cache med en sletningscallback.
- `get(&mut self, key)`: Læs værdien, og opdater hitstatistikken.
- `peek(&self, key)`: Læser værdien uden at opdatere hitstatistikken.
- `set(&mut self, key, val, size)`: Skriver eller opdaterer en post og udskifter, når budgettet overskrides.
- `rm(&mut self, key)`: Sletter efter nøgle.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Viser eller justerer bytebudgettet dynamisk (ved nedskalering udskiftes straks efter LHD, og `OnRm` udløses), viser antal poster og hvorvidt den er tom.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Platformsuafhængig sampling af ledig hukommelse (Linux kombinerer cgroup v2 og `/proc/meminfo`, macOS læser `host_statistics64`) og en adaptiv kapacitetscontroller med klampning til nedre og øvre grænse, ligelig fordeling på shards samt hysterese og debounce.
- `SizeLru`: Generisk cacheinterface; både `Lhd` og `NoCache` implementerer den.
- `NoCache`: No-op-cache, som kan slå cachen fra i generisk kode eller bruges som baseline.
- `ENTRY_OVERHEAD`: Konstant for den faste overhead pr. post.

## Design

- Varm metadata og kold payload er adskilt. Ved sampling til udskiftning scannes kun metadataarrayet med 16 bytes pr. post, hvilket reducerer cacheline-misses.
- Indekset pakker en 32-bit hash og en 32-bit slot i en `u64`; nøglen gemmes kun i payloaden for at undgå gentagen kloning. Lineær sondering kombineret med sletning ved bagudflytning undgår ophobning af gravsten.
- Payloaden gemmer nøglens hashværdi, så udskiftning og flytning af poster ved slutningen ikke kræver, at objektstien scannes igen.
- Ved kold start deles en skrivebeskyttet densitetstabel. Hver alderskategori tildeler hit-, udskiftnings- og densitetsarrays efter behov. Periodisk decay håndterer kun aktiverede kategorier.
- Små caches gennemløber kandidaterne; store caches sampler tilfældigt og sammenligner højst 256 poster. Ved nuldensitet kan man stoppe. Når en eksisterende post forstørres, fjernes den først fra kandidatsættet for at undgå øjeblikkelig udskiftning.

## Kompleksitet

Når hashfordelingen er jævn, og nøglelængden er fast, er den forventede tid for opslag og sletning O(1). Én skrivning, der udskifter e poster, har forventet amortiseret tid O(1 + e). Lange nøgler kræver også, at hash- og sammenligningsomkostninger medregnes; callbacks, destruktion og periodiske statistikopdateringer påvirker også den enkelte latenstid.

Sammenhængende arrays og indeks optager plads proportionalt med det historiske maksimale antal poster; kapaciteten bevares efter sletning. Hvert statistikarray optager 16 KiB, og når alle er aktiveret, udgør de i alt 672 KiB pr. instans.

Afhænger af [fastrand](https://crates.io/crates/fastrand) til sampling og [ihash](https://crates.io/crates/ihash) til hashberegning.

## Baggrund

I 1966 foreslog László Bélády den optimale cache-udskiftningsstrategi MIN/OPT: udskift den post, der fremover vil blive tilgået senest. Strategien kræver forhåndskendskab til fremtidige forespørgsler og kan ikke implementeres direkte.

I 2018 publicerede Nathan Beckmann m.fl. [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) på NSDI, hvor de modellerer cache-udskiftning som et optimeringsproblem, der maksimerer antallet af hits under en fast hukommelsesramme, estimerer det forventede antal hits ud fra historiske adgange og dividerer med postens størrelse for at få hitdensiteten, hvorefter udskiftningsobjekterne vælges på dette grundlag.
