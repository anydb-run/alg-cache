# size_lru

Bufre variablelengde objekt basert på bytebudsjett. LHD fjernar prioritert postar med låg føresegjåe treff per byte, basert på senaste tilgangsintervall og historiske treff.

Objektlagring kan bruke det til å bufre metadata eller populære fragment. Nøkkelen i bufret bør innehalde objektversjon og fragmentposisjon for å unngå at ein les gammalt innhald etter ein overskriving.

## Bruk

Fullstendig køyrbar kode finst i [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Før fjerning kan ein lese verdien som skal takast bort
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Fjernar key={key} val={val}");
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

  // Skriv inn ein post som utløyser fjerning
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Størrelsesparametrar

`size`-parameteren i `set` angir talet på byte verdien sjølv tek opp. Bufret legg automatisk til ein fast overhead på `ENTRY_OVERHEAD` (96 byte) for kvar post og reknar den med i budsjettet.

Dersom éin post med overhead overstig budsjettet, blir han ikkje skriven. Dersom nøkkelen allereie finst, blir den gamle posten fjerna og eit tilbakekall blir utløyst.

Budsjettet avgrensar berre den samla bokførte storleiken på postane. Reservert plass i behaldaren, statistikktabellar og udeklarerte heap-tilordningar påverkar den faktiske minnebruken. Når ein bufrar store objekt, kan ein rekne kostnaden per fragment for å unngå at lengder over `u32`-området blir avkorta.

## Tilbakekall ved fjerning

`OnRm` blir utløyst før ein post slettast eller fjernast. Ein kan lese verdien som skal takast bort med `cache.peek(key)`. Tilbakekallet får berre ei berre-lesande referanse til bufret og kan ikkje endre tilstanden. Overskrivingar som framleis passar innanfor kapasiteten, utløyser ikkje eit tilbakekall.

Når ein ikkje treng eit tilbakekall, bruk `Lhd::new(max)`. Standardtilbakekallet `NoOnRm` utfører ingen ekstra handlingar.

## Grensesnitt

- `Lhd::new(max)`：Oppretta ein cache med eit spesifisert bytebudsjett.
- `Lhd::with_on_rm(max, on_rm)`：Oppretta ein cache med ein fjerningstilbakemelding.
- `get(&mut self, key)`：Les verdien og oppdatera treffstatistikken.
- `peek(&self, key)`：Les verdien utan å oppdatere treffstatistikken.
- `set(&mut self, key, val, size)`：Skriv inn eller oppdater ein post; fjern postar dersom budsjettet blir overskriden.
- `rm(&mut self, key)`：Slegg etter nøkkel.
- `size(&self)`、`max(&self)`、`set_max(&mut self, max)`、`len(&self)`、`is_empty(&self)`：Vis eller juster bytebudsjettet dynamisk (ved reduksjon blir postar straks fjerna etter LHD, og `OnRm` blir utløyst), og vis talet på postar og om cachen er tom.
- `MemProbe`、`SysMemProbe`、`AdaptiveCfg`、`AdaptiveBudget`：Plattformuavhengig prøvetaking av ledig minne (på Linux kombinerer ein cgroup v2 og `/proc/meminfo`, medan macOS les `host_statistics64`) og ein adaptiv justeringskontrollør med nedre og øvre grenser, jamn fordeling over delar og hystere mot støy.
- `SizeLru`：Eit generelt cachegrensesnitt som både `Lhd` og `NoCache` har implementert.
- `NoCache`：Ein no-op-cache som kan slå av cachen i generisk kode eller brukast som baselinje.
- `ENTRY_OVERHEAD`：Konstanten for den faste overkosta per post.

## Design

- Varme metadata er skilt frå kald last. Ved utvaljing gjennom sampling skannar ein berre metadataarrayen med 16 byte per post, noko som reduserer cache-line-misses.
- Indeksen pakkar ein 32-bits hash og ein 32-bits slot i éin `u64`. Nøgkelen blir berre lagra i lasten for å unngå duplettert kloning. Lineær probing med sletting ved bakoverforskyving hindrar opphoping av tombstones.
- Lasten lagrar hashverdien til nøgkelen, så ein treng ikkje skanne objektpaden på nytt ved utvaljing eller flytting av posten ved enden.
- Ved kaldstart deilast éin lesefast tettheitstabell. Kvar alderskategori får tildelt treff-, kasting- og tettheitarrayar ved behov. Periodisk nedskalering handsamar berre aktiverte kategoriar.
- Små hurtigminne traverserer kandidatane, medan store hurtigminne tek tilfeldige utval og samanliknar høgst 256 element. Ein kan stanse så snart ein treff element med null tettheit. Når eit eksisterande element skal utvidast, blir det først fjerna frå kandidatsettet for å unngå umiddelbar kasting.

## Kompleksitet

Når hashfordelinga er jamn og nøkkelengdene er faste, er den forventa tida for oppslag og sletting O(1). Når éin skriving kastar e element, er den forventa amortiserte tida O(1 + e). Lange nøklar krev at ein òg tek omsyn til hashing- og samanlikningskostnaden. Tilbakekall, destruksjon og periodisk oppdatering av statistikk påverkar òg forseinkinga per operasjon.

Minnebruken til dei kontinuerlege arrayane og indeksane er proporsjonal med det høgste talet på element gjennom historia, og kapasiteten blir halden att etter sletting. Kvar statistikkarray tek 16 KiB, og når alle er aktiverte, brukar kvar instans til saman 672 KiB.

Er avhengig av [fastrand](https://crates.io/crates/fastrand) for utval og [ihash](https://crates.io/crates/ihash) for hashing.

## Bakgrunn

I 1966 lanserte László Bélády den optimale hurtigminnekastingsstrategien MIN/OPT: Kast elementet som blir tilgjeve seinast i framtida. Strategien krev førehandskunnskap om framtidige førespurnader og kan difor ikkje implementerast direkte.

I 2018 publiserte Nathan Beckmann og fleire [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) på NSDI. Dei modellerte hurtigminnekasting som eit optimaliseringsproblem der målet er å maksimere talet på treff med fast minne. Dei brukte historisk tilgang for å estimere det forventa talet på treff, delte dette på elementstorleiken for å få trefftettheit, og valde kastingselementet ut frå dette.
