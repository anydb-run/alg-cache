# size_lru

Buffre variable objekter basert på et bytebudsjett. LHD fjerner prioritert poster med lavt forventet antall treff per byte, basert på den seneste tilgangstiden og historiske treffdata.

Objektlagring kan bruke den til å buffre metadata eller populære deler. Cachenøkkelen bør inneholde objektversjonen og delens plassering for å unngå at lesing etter en overskriving gir gammel data.

## Bruk

Se [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs) for fullt fungerende kode.

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Før en post fjernes, kan verdien som skal tas bort, leses
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("eviktet key={key} val={val}");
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

  // Skriv inn én til for å utløse eviktering
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Størrelsesparametrer

`size` i `set` angir antall byte selve verdien opptar. Cachen legger automatisk til en fast overhead på `ENTRY_OVERHEAD` (96 byte) per post og regner den inn i budsjettet.

Hvis en enkelt post inkludert overhead overstiger budsjettet, skrives den ikke. Hvis nøkkelen allerede finnes, fjernes den gamle posten og callbacken utløses.

Budsjettet begrenser bare det samlede postregnskapet. Reservert plass i beholderen, statistikktabeller og uerklærte stakkallokeringer påvirker det faktiske minnebruket. Ved caching av store objekter kan man bruke pragmentering for å unngå å kutte av lengder som overskrir `u32`-omfanget.

## Evikteringscallback

`OnRm` utløses før sletting eller eviktering. Verdien som skal fjernes kan leses via `cache.peek(key)`. Callbacken mottar kun en kun-lesbar cachereferanse og kan ikke endre cacheens tilstand. En overskrivende skrift som får plass, utløser ikke callbacken.

Bruk `Lhd::new(max)` når ingen callback er nødvendig. Standard-callbacken `NoOnRm` utfører ingen ekstra handlinger.

## Grensesnitt

- `Lhd::new(max)`: Oppretter en cache med det angitte bytebudsjettet.
- `Lhd::with_on_rm(max, on_rm)`: Oppretter en cache med slettecallback.
- `get(&mut self, key)`: Leser verdien og oppdaterer treffstatistikk.
- `peek(&self, key)`: Leser verdien uten å oppdatere treffstatistikk.
- `set(&mut self, key, val, size)`: Skriver eller oppdaterer en post; eviker ved overskridelse av budsjettet.
- `rm(&mut self, key)`: Sletter etter nøkkel.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Se eller juster bytebudsjettet dynamisk (ved reduksjon: umiddelbar eviktering per LHD og utløser `OnRm`); se antall poster og om den er tom.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Plattformuavhengig sampling av ledig minne (Linux kombinerer cgroup v2 og `/proc/meminfo`, macOS leser `host_statistics64`) og en adaptiv størrelskontroller med øvre/nedre grenseklamping, fragmentbasert fordeling og histerebedemping.
- `SizeLru`: Et generelt cachegrensesnitt; både `Lhd` og `NoCache` implementerer det.
- `NoCache`: En no-op cache; kan brukes til å deaktivere caching i generisk kode eller som utgangspunkt.
- `ENTRY_OVERHEAD`: En konstant for den faste overheaden per post.

## Design

- Hete metadata er separert fra kald last. Ved eviktering med sampling skanses bare metadata-arrayet (16 byte per post), noe som reduserer cache-line-misses.
- Indeksen pakker en 32-biters hash og en 32-biters slot inn i én `u64`. Nøkler lagres bare i lasten for å unngå unødvendig kloning. Lineær probing med bakoverforskyvning ved sletting, uten opphopning av gravsteiner.
- Lasten lagrer nøkkelens hashverdi, slik at objektstier ikke behøver å skannes på nytt ved eviktering og flytting av endeposter.
- Kald start deler en kun-lesbar tetthetstabell. Aldersklassene tildeler treff-, evikterings- og tetthetsarrayer etter behov. Periodisk avtagelse behandler kun aktiverede klasser.
- Små caches går gjennom kandidatene; store caches trekker tilfeldig, med opptil 256 sammenligninger. Stopp ved null tetthet. Ved utvidelse av en eksisterende post fjernes den først fra kandidatsettet for å unngå umiddelbar eviktering.

## Kompleksitet

Når hashfordelingen er jevna ut og nøkkellengden er fast, er forventet tid for oppslag og sletting O(1). En skrift som eviker e poster har forventet avkortningstid på O(1 + e). Lange nøkler krever i tillegg hashing- og sammenligningskost, og callbacker, destruktører og periodiske statistikkoppdateringer påvirker også enkeltoperasjonens latens.

Kontinuerlige arrayer og indeksrom er proporsjonale med historisk toppantall poster; kapasiteten beholdes etter sletting. Hvert statistikkarray opptar 16 KiB, og med alle aktivert utgjør det totalt 672 KiB per instans.

Bruker [fastrand](https://crates.io/crates/fastrand) for sampling og [ihash](https://crates.io/crates/ihash) for hashberegning.

## Bakgrunn

I 1966 foreslo László Bélády den optimale cache-evikteringsstrategien MIN/OPT: eviker posten som vil bli tilgangt senest i fremtiden. Strategien krever kunnskap om fremtidige forespørsler og kan ikke implementeres direkte.

I 2018 publiserte Nathan Beckmann m.fl. [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) på NSDI, der de modellerte cache-eviktering som et optimeringsproblem: maksimere antall treff ved fastt minne. De estimerte forventede treff fra historisk tilgangsmønster, delte på poststørrelse for å få trefftetthet, og brukte dette til å velge evikteringsmål.
