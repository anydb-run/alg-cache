# size_lru

Objektu aldakorrak byte-aurrekontuaren arabera cachean gorde. LHDk azken sarbideen tartea eta historialeko hit-en egoera kontuan hartuta, byte bakoitzeko espero den hit kopuru txikiagoa duten sarrerak baztertzen ditu lehenengo.

Objektu-biltegiak metadatuak edo zati beroak cacheatzeko erabil dezake. Cache-gakoak objektuaren bertsioa eta zatiaren kokapena eduki behar ditu, gainidazketa idatzi ondoren eduki zaharra irakurtzea saihesteko.

## Erabilera

Kode oso eta exekutagarria [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs) fitxategian dago.

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Baztertu aurretik, kentzeko dagoen balioa irakur daiteke
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Baztertu key={key} val={val}");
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

  // Ondoren, beste sarrera bat idatzi baztertzea eragiteko
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Tamaina-parametroak

`set`-eko `size` balioak balioak berak okupatzen duen byte-kopurua adierazten du. Cacheak automatikoki `ENTRY_OVERHEAD` (96 byte) kostu finkoa gehitzen dio erregistro bakoitzari eta aurrekontuan sartzen du.

Erregistro bakarra gainkargarekin batera aurrekontua gainditzen duenean, ez da idatziko. Gakoa lehendik badago, sarrera zaharra kendu eta callbacka abiaraziko da.

Aurrekontuak sarreren kontu guztizkoa mugatzen du besterik ez. Kontaineraren babes-leia, taula estatistikoak eta deklaratu gabeko pila-asesioek memoria erreal erabileran eragin dezakete. Cache handiagoak gordetzen badira, zatika kalkula daiteke, `u32` tartea gainditzen duen luzera moztea saihatzeko.

## Ezabatze-itulera

`OnRm` giltza ezabatzean edo lagineko ezabatzean aurretik aktibatzen da; `cache.peek(key)` erabilita ezabatuko den balioa irakur daiteke. Itulerak cache murriztuko irakurketa erreferentzia hartzen du soilik; cache egoera aldatu ezin da. Aurrekontuan sartzen diren gainidazketek itulerarik ez dute aktibatzen.

Ez da itulera beharrenean `Lhd::new(max)` erabil daiteke; lehenetsitako `NoOnRm` itulerak ekintza gehiagorik ez du sortzen.

## Interfazea

- `Lhd::new(max)`: byte aurrekontu zehaztutako cachea sortzen du.
- `Lhd::with_on_rm(max, on_rm)`: ezabatze-itulerarekin cachea sortzen du.
- `get(&mut self, key)`: balioa irakurten du eta eraso estatistikak eguneratzen ditu.
- `peek(&self, key)`: balioa irakurten du, eraso estatistikak eguneratu gabe.
- `set(&mut self, key, val, size)`: sarrera idazten edo eguneratzen du; aurrekontua gainditzen bada ezabatzen du.
- `rm(&mut self, key)`: giltzarekin ezabatzen du.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: byte aurrekontua ikusteko edo dinamikoki doitzeko (txikitzean berehala LHDz ezabatzen eta `OnRm` aktibatzen du), sarrera kopurua eta hutsik egoten den jakiteko.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: plataforma-arteko memoria aske neurtzea (Linux-en cgroup v2 eta `/proc/meminfo` konbinatuta; macOS-en `host_statistics64` irakurrita) eta muga goiko/beherako murrizketak, zatika banaketa eta histeresi anti-azkurak dituen auto-moldagarren doiketa-kontrolaria.
- `SizeLru`: cache interfaze orokorra; `Lhd` eta `NoCache` biak inplementatuta.
- `NoCache`: ekintzarik gabeko cachea; kode orokorrean cachea desaktibatzeko edo oinarritzat erabiltzeko.
- `ENTRY_OVERHEAD`: erregistro bakoitzaren finko gastu konstantea.

## Diseinua

- Datu meto beroak eta karga hotzak bereizita. Lagineko ezabatzean, 16 byte/sarreren metadatu taula soilik eskaneatzen da, cache lerroen akatsak murrizteko.
- Indizeak 32 bit-eko hasha eta 32 bit-eko tarte-bidea `u64` batean elkartzen ditu; giltzak kargan soilik gordetzen dira, klonatze bikoiztatzailea saihatzeko. Bilaketa lineala ezabatze mugimenduarekin (back-shift deletion), tombstone akumelarik gabe.
- Kargak giltzaren balore hasha gordetzen du; ezabatzean eta azken sarrera mugitzean ez da beharrezkoa objektu bidea berriro eskaneatzea.
- Abiapen hotzak irakurketa soilik duen dentsitate taula partekatua erabiltzen du. Adin-kategoriak behar bezala banatzen dituz eraso, ezabatze eta dentsitate taulak. Dekaimentzio periodikoak aktibatutako kategoriak soilik prozesatzen ditu.
- Cache txikietan hautagaia biraka egiten da; handietan, lagin aleatorioa erabiltzen da, gehienez 256 sarrera konparatuz. Dentsitate zeroa aurkitzean, gelditu daiteke. Sarrera handitzen bada, lehenik hautaketa-multzoa kanpora ateratzen da, berehalako ezabatzea saihatzeko.

## Konplexutasuna

Hash banaketa uniformea eta giltza luzera finkoa baldintzatzean, bilaketa eta ezabatzearen espero den denbora O(1) da. Idazketa batek e sarrera ezabatzen dituenean, espero den amortizatu denbora O(1 + e) da. Giltza luzeek hash eta konparaketa gastua ere kontuan hartu behar dute; itulerek, suntsitzaileek (destructors) eta estatistika eguneratze periodikoek ere eragin dezakete eragiketa bakoitzaren atzerpenean.

Matrize jarraien eta indizien okupazioa historian zehar sarrera goi-mailarekin proportzionala da; ezabatzean gaitasuna mantentzen da. Estatistika taula bakoitzak 16 KiB okupatzen du; guztia aktibatzean, instantzia bakoitzak 672 KiB guztira.

[fastrand](https://crates.io/crates/fastrand) dependendua laginak hartzeko eta [ihash](https://crates.io/crates/ihash) hashak kalkulatzea.

## Atzerrera

1966an, László Béládyk MIN/OPT cache ezabatze estrategia optimoa proposatu zuen: etorkizunean gehien begituta den sarrera ezabatu. Estrategia hori etorkizuneko eskaerak aurreikusten ditu; ezin da zuzenean inplementatu.

2018an, Nathan Beckmann eta bere taldeak NSDI-n argitaratu zuten [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann); cache ezabatzea memoria finkoan eraso kopurua maximizatzeko optimizazio-problma gisa modelatu zuten, sarbide historikoak erabiliz espero erasok kalkulatuz, sarrera tamainaz zatituz eraso-dentsitatea lortuz, eta horrela ezabatu beharrekoa aukeratzeko.
