# size_lru

Кеширање променљивих објеката у складу са бајтовим буџетом. LHD, на основу најновијих интервала приступа и историјских података о поготцима, прво избаци уносе чији је очекивани број погодака по бајту нижи.

Складиштење објеката може се користити за кеширање метаподатака или популарних делова. Кључ кеша треба да садржи верзију објекта и положај дела како би се избегло читање старог садржаја након преписивања.

## Korišćenje

Kompletan pokretan kod nalazi se u [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Pre uklanjanja moguće je pročitati vred
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Елиминисан key={key} val={val}");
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

  // Поново уписати једну ставку која ће покренути елиминацију
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Параметри величине

Параметар `size` у `set` означава број бајтова које заузима сама вредност. Кеширање аутоматски сваком запису додаје фиксни трошак `ENTRY_OVERHEAD` (96 бајтова) и укључује га у буџет.

Ако један запис заједно са трошковима прелази буџет, неће бити уписан. Ако кључ већ постоји, стари запис се уклања и покреће се повратни позив.

Буџет ограничава само укупан износ

## Povratni poziv za evikciju

`OnRm` se aktivira pre brisanja ili evikcije; vrednost koja će biti uklonjena može se pročitati pomoću `cache.peek(key)`. Povratni poziv dobija samo referencu na keš u režimu čitanja i ne može da menja stanje keša. Prepisivanje unutar kapaciteta ne aktivira povratni poziv.

Kada povratni poziv nije potreban, koristi se `Lhd::new(max)`; podrazumevani povratni poziv `NoOnRm` ne vrši dodatne radnje.

## Interfejs

- `Lhd::new(max)`: kreira keš sa zadatim budžetom u bajtovima.
- `Lhd::with_on_rm(max, on_rm)`: kreira keš sa povratnim pozivom za brisanje.
- `get(&mut self, key)`: čita vrednost i ažurira statistiku pogodaka.
- `peek(&self, key)`: čita vrednost, ne ažurira statistiku pogodaka.
- `set(&mut self, key, val, size)`: upisuje ili ažurira stavku; kada se pređe budžet, vrši se evikcija.
- `rm(&mut self, key)`: briše po ključu.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: pregled ili dinamičko podesavanje budžeta u bajtovima (pri smanjenju kapaciteta odmah se izvršava evikcija po LHD-u i aktivira `OnRm`), pregled broja stavki i da li je keš prazan.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: višepлатформsko uzorkovanje slobodnog prostora u memoriji (na Linux-u kombinuje cgroup v2 i `/proc/meminfo`, na macOS-u čita `host_statistics64`) i adaptivni kontroler dimenzionisanja sa ograničenjem na gornju i donju granicu, ravnomernom podelom na segmente i histerezijom protiv oscilovanja.
- `SizeLru`: univerzalni interfejs za keš; implementiran i u `Lhd` i u `NoCache`.
- `NoCache`: keš bez radnje; u generičkom kodu služi za isključivanje keša ili kao referentna osnova.
- `ENTRY_OVERHEAD`: konstanta fiksnog troška po zapisu.

## Dizajn

- Topli metapodaci odvojeni su od hladnog opterećenja. Pri evikciji uzorkovanjem skenira se samo niz metapodataka (16 bajtova po stavci), čime se smanjuje broj promašaja keš-linija.
- Indeks pakuje 32-bitni hash i 32-bitni slot u jedan `u64`; ključ se čuva samo u opterećenju, čime se izbegava ponovno kloniranje. Linearno traženje sa brisanjem pomeranjem unazad — bez gomilanja nadgrobnih markera.
- Opterećenje čuva hash vrednost ključa, pa pri evikciji i pomeranju krajnjih stavki nije potrebno ponovo skenirati putanje objekta.
- Prilikom hladnog pokretanja koristi se zajednička tabela gustine u režimu čitanja. Za svaku kategoriju starosti po potrebi se dodeljuju nizovi za pogodke, evikcije i gustine. Periodično opadanje obrađuje samo uključene kategorije.
- Mali keševi prolaze kroz sve kandidate, veliki keševi uzorkuju nasumično; poredi se najviše 256 stavki. Kod nulte gustine proces se zaustavlja. Pri uvećavanju postojeće stavke ona se prvo uklanja iz skupa kandidata kako ne bi odmah bila evikcisana.

## Složenost

Kada je raspodela hash-a uniformna i dužine ključeva fiksne, očekivano vreme upita i brisanja

Zauzimanje kontinuiranih nizova i indeksa srazmerno je istorijskom vršnom broju stavki; nakon brisanja zadržava se kapacitet. Svaki statistički niz zauzima 16 KiB, a kada su svi omogućeni, ukupno po instanci iznosi 672 KiB.

Koristi [fastrand](https://crates.io/crates/fastrand) za uzorkovanje, a [ihash](https://crates.io/crates/ihash) za računanje heša.

## Pozadina

Godine 1966. László Bélády predložio je optimalnu strategiju eliminacije iz keša MIN/OPT: eliminiše se stavka koja će se najkasnije ponovo posetiti u budućnosti. Ova strategija zahteva znanje o budućim zahtevima, pa nije direktno realizabilna.

Godine 2018. Nathan Beckmann i saradnici objavili su na NSDI rad [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), u kojem su eliminaciju iz keša modelovali kao problem optimizacije maksimiziranja broja pogodaka pri fiksnoj memoriji: očekivani broj pogodaka procenjuje se na osnovu istorijskih poseta, a zatim se podeli na veličinu stavke da bi se dobila gustina pogodaka, na osnovu čega se bira stavka za eliminaciju.
