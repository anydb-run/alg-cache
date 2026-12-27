# size_lru

Geyma breytilega stóra hluti í skyndiminni með gildisáætlun eftir baitum. LHD forgangsraðar fjarlægingu þeirra innsætja sem hafa lægsta væntanlegan skotmunarfjölda á hvern bait, miðað við nýlegan aðgangstíma og söguleg skotmunagögn.

Hlutaforðun getur notað þetta til að geyma lýsigögn eða oft notaða skammta í skyndiminni. Lykillinn í skyndiminni á að innihalda útgáfu hlutar og staðsetningu skamts, til að koma í veg fyrir að gamalt efni sé lesið eftir yfirskrift.

## Notkun

Fullkomið og keyrslubært kóðasett er í [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Áður en innsæti er fjarlægt er hægt að lesa gildið sem á að fjarlægja
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Fjarlægi key={key} val={val}");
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

  // Skrifaðir einn innsæti aftur til að kalla fram fjarlægingu
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Stærðarstikar

`size` í `set` táknar fjölda baita sem gildið sjálft tekur upp. Skyndiminnið bætir sjálfkrafa föstu aukakostnaðinum `ENTRY_OVERHEAD` (96 baitum) við hvert innsæti og tekur hann með í gildisáætlunina.

Ef innsæti ásamt aukakostnaði fer yfir gildisáætlunina er það ekki skrifað. Ef lykillinn er þegar til staðar er gamla innsætið fjarlægt og afturkallun kallað.

Gildisáætlunin takmarkar aðeins heildarupphæð bókhalds innsætanna. Forvarasvæði í geymslunni, tölfræðiskrár og ótilkynntar hlutbúnaðarúthlutanir hafa áhrif á raunverulega minnisnotkun. Þegar stórir hlutir eru geymdir í skyndiminni má reikna kostnað eftir skömmtum til að koma í veg fyrir að lengdir yfir `u32`-bil séu skornar af.

## Afturkallun við fjarlægingu

`OnRm` kallast áður en innsæti er eytt eða fjarlægt; með `cache.peek(key)` er hægt að lesa gildið sem á að fjarlægja. Afturkallunin fær aðeins óbreytanlega tilvísun í skyndiminnið og má ekki breyta ástandi þess. Yfirskrift sem rúmast er inn í gildisáætlunina kallar ekki á afturkallun.

Ef afturkallun er ekki þörf, notið `Lhd::new(max)`; sjálfgefin afturkallunin `NoOnRm` framkvæmir engar viðbótargerðir.

## Viðmót

- `Lhd::new(max)`: Býr til skyndiminni með tiltekinni gildisáætlun í baitum.
- `Lhd::with_on_rm(max, on_rm)`: Býr til skyndiminni með afturkallun við eyðingu.
- `get(&mut self, key)`: Les gildið og uppfærir skotmunartölur.
- `peek(&self, key)`: Les gildið án þess að uppfæra skotmunartölur.
- `set(&mut self, key, val, size)`: Skrifar eða uppfærir innsæti; ef gildisáætlunin er farið yfir eru innsæti fjarlægð.
- `rm(&mut self, key)`: Eyðir innsæti eftir lykli.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Athuga eða stilla gildisáætlunina í baitum á virkan hátt (þegar hún er lækkuð eru innsæti fjarlægð samkvæmt LHD og `OnRm` kallað strax), sjá fjölda innsætja og hvort skyndiminnið sé autt.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Sýnataka af lausu minni yfir kerfi (á Linux eru cgroup v2 og `/proc/meminfo` sameinuð, á macOS er `host_statistics64` lesið) og sjálfvirk stilling gildisáætlunar með neðri- og efri mörkum, jöfndrætri úthlutun á skammta og hysteresis til að koma í veg fyrir óstöðugleika.
- `SizeLru`: Almengt skyndiminnaviðmót; bæði `Lhd` og `NoCache` hafa útfært það.
- `NoCache`: Skyndiminni sem framkvæmir engar aðgerðir; má nota til að slökkva á skyndiminni í almennum kóða eða sem viðmiðun.
- `ENTRY_OVERHEAD`: Fasti fyrir föstu aukakostnaðinn við hvert innsæti.

## Hönnun

- Hitar lýsigögn og köld gögn eru aðskilin. Við sýnatöku til fjarlægingar er aðeins farið yfir fylki lýsigagna þar sem hvert innsæti tekur 16 bait, sem dregur úr skotmissi skyndiminnislínna.
- Vísanirnar pakka 32-bita hashgildi og 32-bita stöðu í einn `u64`. Lykillinn er aðeins geymdur í gögnunum til að koma í veg fyrir endurtekna afritun. Línuleg leit ásamt fjarlægingu með færslu til baka kemur í veg fyrir að grafar safnist.
- Gögnin geyma hashgildi lyklarans, þannig að þegar innsæti í enda fylkisins er fjarlægt eða fært þarf ekki að fara aftur yfir slóðir hlutanna.
- Við kuldastart er sameiginlegt óbreytanlegt þéttleikafylki notað. Fyrir hverjan aldursflokk eru skotmunar-, fjarlægingar- og þéttleikafylki úthlutað að þörfum. Tímabundin lækkun meðhöndlar aðeins flokka sem virkjaðir eru.
- Í litlum skyndiminni eru möguleikarnir farnir yfir, í stórum skyndiminni eru sýni tekin af handahófi, en að hámarki eru 256 innsæti borin saman. Ef þéttleiki núll er fundinn má hætta. Þegar til staðar innsæti er stækkað er það fyrst fært úr möguleikaflokknum til að koma í veg fyrir að það verði fjarlægt samstundis.

## Flækja

Ef hashgildi dreifast jafnt og lengd lykla er föst, er væntur tími fyrir leitingu og eyðingu O(1). Ef ein skrifað aðgerð fjarlægir e innsæti er útreiknaður tími O(1 + e). Langir lyklar kalla einnig á aukakostnað vegna hashreikninga og samanburða; afturkallanir, eyðingar og tímabundnar uppfærslur á tölfræði hafa einnig áhrif á tafir við hverja aðgerð.

Samfelld fylki og vísanir taka upp pláss sem er í beinu hlutfalli við hámarksfjölda innsætja í sögunni; eftir eyðingu er plássinu haldið. Hvert tölfræðifylki tekur 16 KiB, og þegar öll eru virk tekur hvert dæmi alls upp 672 KiB.

Háð [fastrand](https://crates.io/crates/fastrand) fyrir sýnatöku og [ihash](https://crates.io/crates/ihash) fyrir hashreikning.

## Bakgrunnur

Árið 1966 setti László Bélády fram hina bestu stefnu fyrir fjarlægingu úr skyndiminni, MIN/OPT: fjarlægja það innsæti sem verður ekki notað aftur fyrr en síðast. Þessi stefna krefst þekkingar á framtíðarbeiðnum og er því ekki beinlínis hægt að útfæra hana.

Árið 2018 birtu Nathan Beckmann og fleiri á NSDI greinina [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), þar sem fjarlæging úr skyndiminni var gerð að hámarkunarverkefni þar sem skotmunarfjöldi er hámarkaður við föstu minnisupphæð. Með sögulegum aðgöngugögnum er væntur skotmunarfjöldi metinn, deilt með stærð innsætisins til að fá skotmunarþéttleika, og innsætið sem á að fjarlægja er valið á grundvelli þess.
