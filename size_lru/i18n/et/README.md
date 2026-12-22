# size_lru

Puhverda muutuvate pikkustega objekte baasieelarve järgi. LHD eelistab eemaldada kirjeid, mille oodatav tabamustihedus baasi kohta on madal, lähtudes hiljutistest juurdepääsuvaheaegadest ja ajaloolistest tabamustest.

Objektipuhvrit saab kasutada metandmete või kuumade fragmentide puhverdamiseks. Puhvri võti peab sisaldama objekti versiooni ja fragmendi asukohta, et vältida ülekirjutamise järel vanade andmete lugemist.

## Kasutamine

Terve töötav kood: [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Enne e
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("淘汰 key={key} val={val}");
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

  // Kirjuta veel üks kirje, et vallandada eemaldamine
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Suuruse parameetrid

`set`-i `size` tähistab väärtuse enda hõivatud baitide arvu. Vahemälu lisab automaatselt igale kirjele `ENTRY_OVERHEAD`-i (96 baiti) fikseeritud kulu ja arvestab selle eelarvesse.

Kui üks kirje koos kuluga ületab eelarvet, seda ei kirjutata. Kui võti on juba olemas, eemaldatakse vana kirje ja vallandatakse tagasiside.

Eelarve piirab ainult kirjete arvestatud kogusummat. Konteineri varutud ruum, statistikatabelid ja deklareerimata heap-jaotused mõjutavad tegelikku mälukasutust. Suurte objektide vahemällu salvestamisel saab arvestada fragmentide kaupa, et vältida `u32` vahemikust väljuvate pikkuste kärpimist.

## Eemaldamise tagasiside

`OnRm` vallandub enne kustutamist või eemaldamist ning `cache.peek(key)` abil saab lugeda eemaldatava väärtuse. Tagasiside saab ainult vahemälu lugemisviite ega saa vahemälu olekut muuta. Mahtuvuse piires tehtud ülekirjutamine tagasisidet ei vallanda.

Kui tagasisidet ei vaja, kasuta `Lhd::new(max)`; vaiketalitus `NoOnRm` ei tee täiendavaid toiminguid.

## Liidesed

- `Lhd::new(max)` loob määratud baitideelarvega vahemälu.
- `Lhd::with_on_rm(max, on_rm)` loob kustutamise tagasisidega vahemälu.
- `get(&mut self, key)` loeb väärtuse ja uuendab tabamuste statistikat.
- `peek(&self, key)` loeb väärtuse, ilma tabamuste statistikat uuendamata.
- `set(&mut self, key, val, size)` kirjutab või uuendab kirjet ning eemaldab vajaduse korral eelarve ületamisel vanu kirjeid.
- `rm(&mut self, key)` kustutab kirje võtme järgi.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)` võimaldavad vaadata või dünaamiliselt muuta baitideelarvet (suuruse vähendamisel eemaldatakse kohe LHD järgi ja vallandub `OnRm`), samuti kontrollida kirjete arvu ja tühjuse olekut.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget` võimaldavad platvormidevahelist vaba mälu proovivõtmist (Linuxis kombineeritakse cgroup v2 ja `/proc/meminfo`, macOSis luetakse `host_statistics64`) ning pakuvad kohandatava suuruse reguleerimise kontrollerit, mis kasutab alumist ja ülemist piiri, fragmentide võrdset jaotust ning viivitusega pöörangutõrjet.
- `SizeLru` on universaalne vahemälu liides, mida on rakendatud nii `Lhd` kui ka `NoCache`.
- `NoCache` on tühja tegevusega vahemälu, mida saab üldkoodis vahemälu keelata või baasversioonina kasutada.
- `ENTRY_OVERHEAD` on iga kirje fikseeritud kulu konstant.

## Disain

- Kuumad metaandmed ja külm kandmeosa on eraldatud. Proovivõtmisel eemaldamiseks skaneeritakse ainult 16-baidiseid metaandmeridu, et vähendada vahemälu ridade tabamata jäämist.
- Indeks pakib 32-bitise häši ja 32-bitise pesa ühte `u64`-sse; võtit hoitakse ainult kandmeosas, et vältida korduvaid kloonimisi. Lineaarne otsing koos tagapool nihutatud kustutamistega väldib hauakivide kuhjumist.
- Kandmeosal salvestatakse võtme häšiväärtus, mistõttu eemaldamisel või viimase kirje liigutamisel pole objekti teed uuesti skaneerida vaja.
- Külma käivituse ajal kasutatakse ühist ainult lugemisega tihedustabelit. Iga vanusekategooria jaoks eraldatakse vajaduse järgi tabamuste, eemaldamiste ja tiheduse massiivid. Perioodiline vähenemine käsitleb ainult aktiveeritud kategooriaid.
- Väikese vahemälu puhul läbikäidakse kandidaadid järjest, suure vahemälu puhul võetakse juhuslik proov, võrreldes maksimaalselt 256 kirjet. Nulltiheduse korral võib protsessi lõpetada. Olemasoleva kirje suurendamisel eemaldatakse see esmalt kandidaadihulgast, et vältida kohest eemaldamist.

## Tõhusus

Kui häšid on ühtlaselt jaotatud ja võtmete pikkus on fikseeritud, on päringute ja kustutamiste oodatav aeg O(1). Üks kirjutamine eemaldab e kirjet ning oodatav amortiseeritud aeg on O(1 + e). Pikkade võtmete puhul tuleb arvestada ka häšimise ja võrdlemise kulu; tagasiside, destruktorid ning perioodilised statistikaülesanded mõjutavad samuti ühe toimingu viivitust.

Järjestikused massiivid ja indeksid hõivavad ruumi, mis on proportsionaalne ajaloolise maksimaalse kirjete arvuga; pärast kustutamist säilitatakse see maht. Iga statistika-massiiv hõivab 16 KiB ning kõigi korraga lubamisel kulutab iga instants kokku 672 KiB.

Sõltub proovivõtmiseks [fastrand](https://crates.io/crates/fastrand) -ist ja häšimiseks [ihash](https://crates.io/crates/ihash) -ist.

## Taust

1966. aastal pakkus László Bélády välja optimaalse vahemälu eemaldamise strateegia MIN/OPT: eemaldada kirje, mida külastatakse tulevikus kõige hiljem. See strateegia eeldab tulevaste päringute teadmist ja pole seetõttu vahetult rakendatav.

2018. aastal avaldasid Nathan Beckmann ja teised NSDI konverentsil artikli [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), milles modelleeriti vahemälu eemaldamist optimeerimisülesandena, mille eesmärk on fikseeritud mälu korral maksimeerida tabamuste arv. Oodatavat tabamuste arvu hinnati ajalooliste juurdepääsude põhjal ning seejärel jagati see kirje suurusega, et saada tabamustihedus, mille alusel valiti eemaldatav objekt.
