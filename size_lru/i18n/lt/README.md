# size_lru

Cacheja kintamo dydžio objektus pagal baitų biudžetą. LHD, remdamasis naujausiais prieigos intervalais ir ankstesniais pataikymais, pirmiausia šalina elementus, kurių tikėtinas pataikymų skaičius vienam baitui yra mažesnis.

Objektų saugykla gali naudoti ją metaduomenims arba dažnai pasiekiamiems fragmentams talpykluoti. Talpyklos raktas turėtų apimti objekto versiją ir fragmento vietą, kad po perrašymo nebūtų perskaitomas senas turinys.

## Naudojimas

Pilną veikiančią kodą žr. [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Prieš šalinant galima perskaityti tuoj busimą pašalinti vertę
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Šalinamas key={key} val={val}");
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

  // Tada įrašykite dar vieną įrašą, kad suaktyvintumėte šalinimą
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Dydžio parametras

`set` parametras `size` nurodo pačios vertės užimamų baitų skaičių. Talpykla kiekvienam įrašui automatiškai prideda fiksuotas `ENTRY_OVERHEAD` (96 baitų) sąnaudas ir jas įtraukia į biudžetą.

Jei vieno įrašo dydis kartu su papildomomis sąnaudomis viršija biudžetą, jis neįrašomas. Jei toks raktas jau egzistuoja, senas elementas pašalinamas ir suaktyvinama grąžinamoji funkcija.

Biudžetas riboja tik visų elementų apskaitos sumą. Konteinerio rezervuota vieta, statistikos lentelės ir neskelbiamos krūvos paskirstymo sąnaudos veikia faktinę atminties naudojimo apimtį. Talpinant didelius objektus galima apskaičiuoti mokestį pagal fragmentus, kad ilgiai, viršijantys `u32` diapazoną, nebūtų apkarpomi.

## Grąžinamoji funkcija šalinant

`OnRm` suaktyvinama prieš šalinant arba pašalinant elementą; per `cache.peek(key)` galima perskaityti tuoj busimą pašalinti vertę. Grąžinamoji funkcija gauna tik neskaitomą talpyklos nuorodą ir negali keisti talpyklos būsenos. Pakeitimas, telpantis į talpyklą, grąžinamosios funkcijos nesukelia.

Jei grąžinamosios funkcijos nereikia, naudokite `Lhd::new(max)`; numatytoji grąžinamoji funkcija `NoOnRm` neatlieka jokių papildomų veiksmų.

## Sąsajos

- `Lhd::new(max)`: sukuria talpyklą su nurodytu baitų biudžetu.
- `Lhd::with_on_rm(max, on_rm)`: sukuria talpyklą su šalinimo grąžinamąja funkcija.
- `get(&mut self, key)`: perskaito vertę ir atnaujina pataikymų statistiką.
- `peek(&self, key)`: perskaito vertę neatnaujindama pataikymų statistikos.
- `set(&mut self, key, val, size)`: įrašo arba atnaujina elementą; biudžetui viršijus šalina elementus.
- `rm(&mut self, key)`: pašalina elementą pagal raktą.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: peržiūri arba dinamiškai keičia baitų biudžetą (sumažinus biudžetą iškart pagal LHD šalinami elementai ir suaktyvinama `OnRm`), taip pat peržiūri elementų skaičių ir tuštumos būseną.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: platformoms tarpusavyje pritaikytas laisvos atminties ėminių ėmimas (Linux derina cgroup v2 ir `/proc/meminfo`, macOS skaito `host_statistics64`), taip pat adaptacinis talpos reguliavimo valdiklis su apatinėmis ir viršutinėmis ribomis, fragmentų pasiskirstymu ir vėlavimu, apsaugančiu nuo svyravimų.
- `SizeLru`: universali talpyklos sąsaja; ją įgyvendino ir `Lhd`, ir `NoCache`.
- `NoCache`: tuščios operacijos talpykla, kurią galima panaudoti apibendrintame kode talpyklai išjungti arba kaip bazinę versiją.
- `ENTRY_OVERHEAD`: fiksuotų sąnaudų konstanta kiekvienam įrašui.

## Projektavimas

- Karšti metaduomenys atskiriami nuo šaltos naudos. Ėminių ėmimo šalinimo metu skenuojamas tik 16 baitų dydžio metaduomenų masyvas, todėl sumažėja talpyklos eilutės pataikymų praradimas.
- Indeksas supakuoja 32 bitų maišos reikšmę ir 32 bitų lizdą į vieną `u64`, o raktas saugomas tik naudos dalyje, kad nebūtų atliekamas pasikartojantis klonavimas. Tiesinis ieškojimas su šalinimu, naudojant elementų perkėlimą atgal, neleidžia kauptis „kapo ženklams".
- Naudos dalyje saugoma rakto maišos reikšmė, todėl šalinant ir perkeliant galinį elementą nereikia iš naujo skenuoti objekto kelio.
- Pradiniame paleidime bendrai naudojama neskaitoma tankio lentelė. Kiekvienai amžiaus kategorijai pagal poreikį paskirstomos pataikymų, šalinimų ir tankio lentelės. Periodinis mažinimas apdoroja tik įjungtas kategorijas.
- Mažoms talpykloms peržiūrimi kandidatai, o didelėms talpykloms atsitiktinai renkami ėminiai, palyginant ne daugiau kaip 256 elementus. Aptikus nulinį tankį galima sustoti. Didinant esamą elementą, jis pirmiausia pašalinamas iš kandidatų rinkinio, kad nebūtų iškart pašalintas.

## Sudėtingumas

Kai maišos reikšmės pasiskirsto tolygiai, o raktų ilgis yra fiksuotas, užklausos ir šalinimo tikėtina trukmė yra O(1). Įrašas, pašalinantis e elementų, turi tikėtiną amortizuotąją trukmę O(1 + e). Ilgi raktai taip pat reikalauja įtraukti maišos ir palyginimo sąnaudas; grąžinamosios funkcijos, destruktorius ir periodinės statistikos atnaujinimai taip pat veikia vienos operacijos vėlavimą.

Nuoseklūs masyvai ir indeksai užima vietą, proporcingą didžiausiam istoriškai pasiektam elementų skaičiui; po šalinimo išlaikoma rezervuota talpa. Kiekviena statistikos lentelė užima 16 KiB, todėl visiškai įjungus jas kiekvienas egzempliorius iš viso užima 672 KiB.

Priklauso nuo [fastrand](https://crates.io/crates/fastrand) ėminių ėmimo ir [ihash](https://crates.io/crates/ihash) maišos skaičiavimo.

## Istorija

1966 m. László Bélády pasiūlė optimalią talpyklos šalinimo strategiją MIN/OPT: šalinti elementą, kuris ateityje bus pasiektas vėliausiai. Šiai strategijai reikia iš anksto žinoti būsimas užklausas, todėl jos tiesiogiai įgyvendinti negalima.

2018 m. Nathan Beckmann ir kiti NSDI konferencijoje paskelbė [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), kurioje talpyklos šalinimas modeliuojamas kaip optimalizavimo uždavinys, siekiant didžiausio pataikymų skaičiaus esant fiksuotai atminties apimčiai. Remiantis istorine prieiga įvertinamas tikėtinas pataikymų skaičius, padalijamas iš elemento dydžio ir gaunamas pataikymų tankis; pagal jį pasirenkamas šalinamas objektas.
