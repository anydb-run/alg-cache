# size_lru

Kasheer veranderlikgrootte-objekte volgens 'n bytebegroting. LHD kies, op grond van onlangse toegangsintervalle en historiese trefgevalle, voorkeur items met 'n laer verwagte aantal treffers per byte vir uitskakeling.

Objekberging kan gebruik word om metadata of gewilde skyfies te kasheer. Die kasheersleutel moet die objekweergawe en skyfieposisie insluit om te voorkom dat ou inhoud ná 'n oorskryf gelees word.

## Gebruik

Vir volledige, uitvoerbare kode, kyk na [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Die waarde wat binnekort uitgeskakel sal word, kan voor uitskakeling gelees word
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Uitgeskakel: key={key} val={val}");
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

  // Skryf nog een item om uitskakeling te aktiveer
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Grootteparameters

Die `size` van `set` dui die aantal grepe aan wat die waarde self inneem. Die kas voeg outomaties 'n vaste oerkoste van `ENTRY_OVERHEAD` (96 grepe) by elke rekord en tel dit by die begroting.

Wanneer 'n enkele rekord, insluitend die oerkoste, die begroting oorskry, word dit nie geskryf nie. As die sleutel reeds bestaan, word die ou item verwyder en die terugroepaktiwiteit geaktiveer.

Die begroting beperk slegs die totale boekhouding van items. Vooraf toegewese ruimte in die houers, statistiektafels en ongemelde roektoewysings beïnvloed die werklike geheuegebruik. Wanneer groot voorwerpe in die kas geplaas word, kan hulle per fragment bereken word om afkapting van lengtes wat die `u32`-bereik oorskry, te voorkom.

## Uitskakelingsterugroep

`OnRm` word geaktiveer voor verwydering of uitskakeling, en `cache.peek(key)` kan gebruik word om die waarde wat binnekort verwyder sal word, te lees. Die terugroepaktiwiteit ontvang slegs 'n slegs-leesverwysing na die kas en kan nie die kas se toestand verander nie. 'n Oorskrywing wat binne die kapasiteit pas, aktiveer nie die terugroepaktiwiteit nie.

Wanneer geen terugroepaktiwiteit nodig is nie, gebruik `Lhd::new(max)`. Die verstek-terugroepaktiwiteit `NoOnRm` veroorsaak geen bykomende optrede nie.

## Koppelvlak

- `Lhd::new(max)`：Skep 'n kas met die gespesifiseerde bytebudget.
- Skep ’n kas met ’n verwyderings-terugskakeling.
- Lees die waarde en werk die trefstatistiek by.
- Lees die waarde sonder om die trefstatistiek by te werk.
- Skrif of werk die item by; as die tekenbudget oorskry word, word dit uitgeskakel.
- Verwyder volgens sleutel.
- `size(&self)`、`max(&self)`、`set_max(&mut self, max)`、`len(&self)`、`is_empty(&self)`：Kyk na of pas die bytebudget dinamies aan (wanneer dit verklein word, word items onmiddellik volgens LHD uitgeskakel en word `OnRm` geaktiveer); kyk na die aantal items en of die kas leeg is.
- Platformoorskrydende steekproefneming van beskikbare geheue (Linux kombineer cgroup v2 en `/proc/meminfo`, macOS lees `host_statistics64`), asook ’n aanpasbare beheerder vir kapasiteitsaanpassing met onder- en bovengrense, gelyke verdeling oor segmente en vertragingsontkoppeling.
- ’n Algemene kas-koppelvlak; `Lhd` en `NoCache` is albei reeds geïmplementeer.
- ’n Kas met geen operasies nie; dit kan in generiese kode gebruik word om die kas uit te skakel of as ’n basislyn te dien.
- `ENTRY_OVERHEAD`：Die vaste oerkostekonstante vir elke rekord.

## Ontwerp

- Skei warm metadata van koue data. Wanneer steekproefgebaseerde uitskakeling plaasvind, word slegs die metadata-reeks, met 16 teken per item, gescande om kasreël-mis te verminder.
- Die indeks pak ’n 32-bis-hashingwaarde en ’n 32-bis-gleuf in een `u64`; sleutels word slegs in die data bewaar om herhaalde klonering te vermy. Lineêre sondering word saam met agterwaartse verwydering gebruik, sonder die opeenhoping van grafstene.
- Die data bewaar die hashingwaarde van die sleutel, sodat die objekpad nie weer gescande hoef te word wanneer items uitgeskakel of na die einde verskuif word nie.
- Tydens ’n koue begin word ’n gedeelde, slegs-leesdigtheidskaart gebruik. Tref-, uitskakelings- en digtheidsreekse word volgens die behoeftes van elke ouderdomskategorie toegewys. Tydperkafname behandel slegs die kategorieë wat geaktiveer is.
- Vir klein kasse word die kandidate deurgeloop; vir groot kasse word ewekansige steekproewe geneem, met hoogstens 256 items wat vergelyk word. Wanneer ’n digtheid van nul aangetref word, kan die proses stop. Wanneer ’n bestaande item uitgebrei word, word dit eers uit die kandidaatversameling verwyder om te voorkom dat dit onmiddellik uitgeskakel word.

## Kompleksiteit

Wanneer die hashing eweredig versprei is en sleutels ’n vaste lengte het, is die verwagte tyd vir navrae en verwyderings O(1). Wanneer een skryfoperasie e items uitskakel, is die verwagte afgeleende tyd O(1 + e). Lang sleutels vereis ook dat hashing- en vergelykingskoste ingesluit word; terugskakelings, dekonstruksie en tydperkstatistiekbewerkings beïnvloed ook die vertraging per operasie.

Die aaneenlopende reeks en indeks neem geheue in verhouding tot die historiese piek-aantal items in beslag, en behou die kapasiteit ná verwydering. Elke statistiese reeks beslaan 16 KiB; wanneer almal geaktiveer is, gebruik elke instansie altesaam 672 KiB.

Vertrou op [fastrand](https://crates.io/crates/fastrand) vir steekproefneming en [ihash](https://crates.io/crates/ihash) vir hashing.

## Agtergrond

In 1966 het László Bélády die optimale kasuitskakelingsstrategie MIN/OPT voorgestel: skakel die item uit wat in die toekoms die laatst besoek sal word. Hierdie strategie vereis dat toekomstige versoeke vooraf bekend is en kan dus nie direk geïmplementeer word nie.

In 2018 het Nathan Beckmann en ander by NSDI [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) gepubliseer. Hulle het kasuitskakeling gemodelleer as ’n optimaliseringsprobleem waarin die aantal treffe onder ’n vaste geheuebeperking maksimeer word. Hulle het historiese toegang gebruik om die verwagte aantal treffe te skat, dit deur die itemgrootte gedeel om die treffdigtheid te verkry, en op grond daarvan die item vir uitskakeling gekies.
