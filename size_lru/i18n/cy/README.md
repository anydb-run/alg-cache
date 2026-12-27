# size_lru

Cachefir eitemau o hyd newid o fewn budget bytes. Mae LHD yn seiliedig ar y bwlch mynediad diweddaraf a phatrwm taro hanesyddol, yn bwriedu gollyngu eitemau â nifer is o daro disgwyliedig fesul byted.

Gall storiant eitemau ei ddefnyddio i gachel metadada neu draniadau poeth. Dylai allweddau'r cachel gynnwys fersiwn yr eitem a phosition y draniad, i atal darllen cynnwys hen ar ôl ysgrifennu dros.

## Defnyddio

Gellir gweld cod cyflawn gweithredaddd ar [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Cyn gollyng, gellir darllen y gwerth a fewyb annwyd
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("gollyng key={key} val={val}");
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

  // Ysgrifennu un rhagor i ddarganfod gollyng
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parametrâu maint

Mae `size` yn `set` yn cynrychioli nifer o bytes a ddefnyddir gan y gwerth ei hun. Mae'r cachel yn ychwanegu targybod arferol `ENTRY_OVERHEAD` (96 byted) yn awtomatig i bob cofnod a'i gymryd o'r budget.

Os y cofnod unigol a'i targybod yn troddros y budget, ni chaem ef yn cael ei ysgrifennu. Os yw'r allwedd eisoes yn bodi, tynnir y cofnod hen a chael y gwrthgael.

Mae'r budget yn cyfyngu dim ond ar gyfanswm cyfrif cofnodau. Mae lleoli ar gadw'r gweunydd, tablau istatif a dosbarthiadau blynyddol heb eu dangos yn effeithio ar ddefnyd mewn gwirionedd. Wrth gachel eitemau mawr, gellir cyfrif gan draniadau i atal torri hyd sydd yn troddros ystod `u32`.

## Gwrthgael gollyng

Mae `OnRm` yn cael ei chael cyn gollyng neu gollyng, ac gellir darllen y gwerth a fewyb annwyd drwy `cache.peek(key)`. Mae'r gwrthgael ond yn cael cyfeiriad gael y cachel, ac ni ellir newid cyflwr y cachel. Ni chael gollyng wrth ysgrifennu dros eitem a fewyb annwyd.

Os na chael gael, defnyddiwch `Lhd::new(max)`; mae'r gwrthgael gwreiddiol `NoOnRm` dim yn achosi dim mwy.

## Rhyngwyneb

- `Lhd::new(max)`: creu cachel gyda budget bytes penodol.
- `Lhd::with_on_rm(max, on_rm)`: creu cachel gyda gwrthgael gollyng.
- `get(&mut self, key)`: darllen gwerth a diweddaru istatif taro.
- `peek(&self, key)`: darllen gwerth, heb ddiweddaru istatif taro.
- `set(&mut self, key, val, size)`: ysgrifennu neu ddiweddaru cofnod, gollyng pan yn troddros y budget.
- `rm(&mut self, key)`: gollyng yn ôl allwedd.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: golygu neu addasu budget bytes yn ddeuamateg (gollyng yn syth yn ôl LHD a chael `OnRm` pan yn lleihau), golygu nifer cofnodau a bod yn wag neu na.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: samplu mewn gwagle ar draws platfform (Linux yn defnyddio cgroup v2 a `/proc/meminfo` gyda'i gilydd, macOS yn darllen `host_statistics64`) a rheolydd addasu deuamateg â chlampio terfannau uchaf a isaf, rhannu draniadau yn gyfartalog, a hysteresis i atal ymchwilio.
- `SizeLru`: rhyngwyneb cachel cyffredinol, mae `Lhd` a `NoCache` wedi'u cyflawn.
- `NoCache`: cachel dim-dewr, gellir cael cachel i ffwrdd mewn cod genrig neu ei ddefnyddio fel sail.
- `ENTRY_OVERHEAD`: cysonyn targybod ar gyfer pob cofnod.

## Dyluniad

- Gwynewyd metadada poeth oddi wrth bwythau oer. Wrth samplu gollyng, dim ond dolygu ar arheg metadada 16 byted fesul cofnod, gwanhau gollyng llinellau cachel.
- Mae'r rhestri yn pacio hash 32-git a chroesgynull 32-git mewn un `u64`; mae allweddau'n cael eu cadw yn y pwythau yn unig, gan osgoi clonio ailadroddus. Mae cymhlyg llinol gyda chollyng yn ôl y terfyn, dim codi tawys.
- Mae pwythau'n cadw hash yr allwedd, felly ni chael ail-dolygu llwybr eitemau wrth gollyng neu symud cofnodau terfynol.
- Wrth gynefin oer, mae trefn ddim ond dwysedd sy'n cael ei ddefnyddio. Mae pob dosbarth oed yn ddefnyddio daro, gollyng a dolyng arhegau ar gyfnewir. Dim ond y dosbarth sydd wedi'u cael yn gweithio sy'n cael effaith gan ddirgrynedig.
- Mae cachel bach yn dolygu cansymerau, mae cachel mawr yn samplu ar hap, dim ond 256 cofnod yn cael eu cymharu ar y mwyaf. Gallwch chi stopio os ceir dwysedd sero. Wrth ymestyn cofnod presennol, symudodd o'r set cansyrdd yn gyntaf i osgoi cael ei gollyng yn syth.

## Cymhlethdod

Pan mae dosraniad hash yn gyfartal a hyd allwedd yn sefydlog, mae amser disgwyliedig arfer a gollyng yn O(1). Mae gollwng unwaith yn gollyng e cofnod, amser disgwyliedig taro yn O(1 + e). Mae allweddau hir yn gofyn am gost hash a chymharu; mae ceisiau, diraddio a diweddiadau istatif cyfnodol hefyd yn effeithio ar hwaniad unwaith.

Mae arhegau cydlynol a rhestri'n cymryd gofod yn gyfrannol â nifer uchaf cofnodau hanesyddol, gellir cadw y capasiti ar ôl gollyng. Mae pob arheg istatif yn cymryd 16 KiB; wrth i bob un gael ei chael, mae cyfanswm pob enghraifft yn 672 KiB.

Mae'n dibynnu ar [fastrand](https://crates.io/crates/fastrand) ar gyfer samplu, [ihash](https://crates.io/crates/ihash) ar gyfer cyfrifo hash.

## Cefndir

Yn 1966, gadawyd gan László Bélády y strator gwellaf ar gyfer gollyng cachel MIN/OPT: gollyng y cofnod sydd wedi cael ei gael yn hwyrach yn y dyfodol. Mae angen rhagofalu cais dyfodol ar y strator hwn, ac ni ellir ei gyflawn yn uniongyrchol.

Yn 2018, cyhoeddodd Nathan Beckmann et al. yn NSDI [LHD: Gwellu Cyfradd Taro Cachel trwy Uchafu Dwysedd Taro](https://www.usenix.org/conference/nsdi18/presentation/beckmann), gan ddelio gollyng cachel fel broblem optimeiddio nifer daro dan amod mewn sefydlog, gan ddefnyddio cyfrano hanesyddol i amcangyfrifo nifer disgwyliedig daro, yna rhannu gan maint cofnod i gael dwysedd taro, a ddefnyddio hynny i ddewis y cofnodau i'w gollyng.
