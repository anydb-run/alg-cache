# size_lru

Predpomnjenje objektov spremenljive dolžine z bajtnim proračunom. LHD glede na nedavne intervale dostopa in zgodovino zadetkov prednostno izloča vnose z nižjim pričakovanim številom zadetkov na bajt.

Shramba objektov ga lahko uporabi za predpomnjenje metapodatkov ali vročih fragmentov. Ključ predpomnilnika naj vsebuje različico objekta in lokacijo fragmenta, da se po prepisu ne bi brala stara vsebina.

## Uporaba

Celotna delujoča koda je na voljo v [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Pred izločitvijo lahko preberete vrednost, ki bo odstranjena
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("izločitev key={key} val={val}");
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

  // Nato vpišite še en vnos, da sprožite izločitev
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parameter velikosti

`size` pri `set` pomeni število bajtov, ki jih zaseda sama vrednost. Predpomnilnik vsakemu vnosu samodejno doda fiksne stroške `ENTRY_OVERHEAD` (96 bajtov) in jih vključi v proračun.

Če posamezen vnos skupaj s stroški preseže proračun, se ne zapiše. Če ključ že obstaja, se stari vnos odstrani in sproži povratni klic.

Proračun omejuje le skupno obračunano vrednost vnosov. Rezerviran prostor vsebnika, tabele statistike in neprijavljene dodelitve na kopici vplivajo na dejansko porabo pomnilnika. Pri predpomnjenju velikih objektov lahko obračunavate po fragmentih, da se izognete rezanju dolžin, ki presegajo obseg `u32`.

## Povratni klic ob izločitvi

`OnRm` se sproži pred izbrisom ali izločitvijo; vrednost, ki bo odstranjena, lahko preberete s `cache.peek(key)`. Povratni klic prejme le bralni sklic na predpomnilnik in ne more spremeniti stanja predpomnilnika. Prepis, ki se prilega proračunu, ne sproži povratnega klica.

Če povratnega klica ne potrebujete, uporabite `Lhd::new(max)`; privzeti povratni klic `NoOnRm` ne izvede nobenega dodatnega dejanja.

## Vmesnik

- `Lhd::new(max)`: ustvari predpomnilnik z določenim proračunom v bajtih.
- `Lhd::with_on_rm(max, on_rm)`: ustvari predpomnilnik s povratnim klicem ob izbrisu.
- `get(&mut self, key)`: prebere vrednost in posodobi statistiko zadetkov.
- `peek(&self, key)`: prebere vrednost, ne da bi posodobil statistiko zadetkov.
- `set(&mut self, key, val, size)`: zapiše ali posodobi vnos, ob prekoračitvi proračuna pa izvaja odstranitev.
- `rm(&mut self, key)`: izbriše po ključu.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: preverjanje ali dinamično prilagajanje proračuna v bajtih (ob zmanjšanju takojšnja odstranitev po LHD in sprožitev `OnRm`), preverjanje števila vnosov in praznosti.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: vzorčenje prostega pomnilnika prek platform (na Linuxu kombinacija cgroup v2 in `/proc/meminfo`, na macOS branje `host_statistics64`) ter adaptivni krmilnik prilagajanja velikosti s pritiskanjem med zgornjo in spodnjo mejo, enakomerno porazdelitvijo po koščkih in preprečevanjem nihanj s histerezo.
- `SizeLru`: splošno vmesno za predpomnjenje; `Lhd` in `NoCache` sta oba implementirana.
- `NoCache`: predpomnjenje brez dejanskih operacij, omogoča izklop predpomnjenja v generični kodi ali služi kot referenčna vrednost.
- `ENTRY_OVERHEAD`: konstanta za fiksne stroške na vnos.

## Zasnova

- Vroči metapodatki in hladne obremenitve sta ločena. Pri vzorčni odstranitvi se pregleda samo metapodateljsko polje s 16 bajti na vnos, kar zmanjša število spregrepanih vrstic predpomnilnika.
- Indeks spakuje 32-bitni hash in 32-bitno celico v eno `u64`; ključi so shranjeni le v obremenitvi, kar prepreči ponovno kloniranje. Linearno raziskovanje v kombinaciji z odstranjevanjem z premikom nazaj, brez nabiranja grobov.
- Obremenitev hrani vrednost hasha ključa, zato pri odstranitvi in premiku končnega vnosa ni treba ponovno preiskovati poti do objekta.
- Ob hladnem zagonu je skupna tabela gostote, dostopna samo za branje. Posamezne starostne kategorije po potrebi dodelijo polja za zadetke, odstranitve in gostoto. Periodično razpadanje obravnava samo omogočene kategorije.
- Majhni predpomnjeniki sprehodajo kandidate, veliki pa naključno vzorčijo; primerja se največ 256 vnosov. Ob gostoti, enaki ničeli, je mogoče takoj stati. Ob razširitvi obstoječega vnosa se ga najprej odstrani iz množice kandidatov, da preprečimo takojšnjo odstranitev.

## Komplexnost

Če je porazdelitev hasha enakomerna in dolžina ključev fiksna, je pričakovani čas poizkva in brisanja O(1). En pisanje, ki odstrani e vnosov, ima pričakovan amortiziran čas O(1 + e). Za dolge ključe je treba upoštevati tudi strošek hashanja in primerjanja; povratni klici, destruktorji in periodična posodobitev statistik vplivajo tudi na zakasnitev posamezne operacije.

Zasedba zaporednih polj in indeksa je sorazmerna s zgodovinskim vrhom števila vnosov; po brisanju se kapaciteta ohrani. Vsako statistično polje zavzame 16 KiB, pri polnem omogočanju skupaj 672 KiB na instanco.

Odvisno od [fastrand](https://crates.io/crates/fastrand) za vzorčenje in [ihash](https://crates.io/crates/ihash) za izračun hasha.

## Ozadje

Leta 1966 je László Bélády predlagal optimalno strategijo odstranjevanja iz predpomnilnika MIN/OPT: odstranitev vnosa, ki bo prihodnje obiskan najpozneje. Ta strategija zahteva predvidenje prihodnjih zahtevkov in ni neposredno izvedljiva.

Leta 2018 so Nathan Beckmann in soavtorji na NSDI objavili [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), v katerem so odstranjevanje iz predpomnilnika modelirali kot optimacijsko nalogo maksimizacije števila zadetkov pri fiksni količini pomnilnika: s pomočjo zgodovinskega dostopanja ocenijo pričakivano število zadetkov, ga delijo s velikostjo vnosa za gostoto zadetkov in na podlagi tega izberejo vnos za odstranitev.
