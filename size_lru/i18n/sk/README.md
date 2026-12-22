# size_lru

Kachérujte premenlivé objekty podľa bajtového rozpočtu. LHD na základe najnovších intervalov prístupu a histórie zásahov uprednostňuje odstránenie položiek s nižším očakávaným počtom zásahov na bajt.

Úložisko objektov možno použiť na ukladanie metadát alebo často pristupovaných fragmentov do vyrovnávacej pamäte. Kľúč vyrovnávacej pamäte by mal obsahovať verziu objektu a polohu fragmentu, aby sa po prepísaní zabránilo načítaniu starého obsahu.

## Použitie

Úplný spustiteľný kód nájdete v [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Pred odstránením možno načítať hodnotu, ktorá bude odstránená
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Odstránenie key={key} val={val}");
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

  // Ďalším zápisom sa spustí odstránenie
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parametre veľkosti

Parameter `size` v `set` udáva počet bajtov, ktoré zaberie samotná hodnota. Vyrovnávacia pamäť automaticky ku každému záznamu pripočíta pevný náklad `ENTRY_OVERHEAD` (96 bajtov) a započíta ho do rozpočtu.

Ak jeden záznam vrátane nákladov prekročí rozpočet, nezapisuje sa. Ak daný kľúč už existuje, stará položka sa odstráni a spustí sa spätné volanie.

Rozpočet obmedzuje iba

## Spätné volanie pri vyradení

`OnRm` sa spustí pred odstránením alebo vyradením; pomocou `cache.peek(key)` možno načítať hodnotu, ktorá sa má odstrániť. Spätné volanie dostane iba referenciu na vyrovnávaciu pamäť iba na čítanie a nemôže meniť jej stav. Prekryvné zápisy, ktoré sa zmestia do rozpočtu, spätné volanie nespúšťajú.

Ak spätné volanie nie je potrebné, použite `Lhd::new(max)`. Výchozie spätné volanie `NoOnRm` nevykonáva žiadne dodatočné akcie.

## Rozhranie

- `Lhd::new(max)`: Vytvorí vyrovnávaciu pamäť s určeným rozpočtom v bajtoch.
- `Lhd::with_on_rm(max, on_rm)`: Vytvorí vyrovnávaciu pamäť so spätným volaním pri odstránení.
- `get(&mut self, key)`: Načíta hodnotu a aktualizuje štatistiky zásahov.
- `peek(&self, key)`: Načíta hodnotu bez aktualizácie štatistík zásahov.
- `set(&mut self, key, val, size)`: Zapíše alebo aktualizuje položku; pri prekročení rozpočtu vyradí položky.
- `rm(&mut self, key)`: Odstráni položku podľa kľúča.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Zobrazenie alebo dynamická úprava rozpočtu v bajtoch (pri zmenšení sa okamžite podľa LHD vyradia položky a spustí sa `OnRm`), zobrazenie počtu položiek a informácia, či je prázdna.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Napriečplatformové vzorkovanie voľnej pamäte (na Linuxe kombinácia cgroup v2 a `/proc/meminfo`, na macOS čítanie `host_statistics64`) a adaptívny regulátor kapacity s dolnou a hornou hranicou, vyrovnaným rozdelením medzi segmenty a hysterezným tlmením proti kolísaniu.
- `SizeLru`: Univerzálne rozhranie vyrovnávacej pamäte; `Lhd` aj `NoCache` ho implementujú.
- `NoCache`: Vyrovnávacia pamäť bez operácií, ktorú možno v generickom kóde použiť na vypnutie vyrovnávacej pamäte alebo ako základnú líniu.
- `ENTRY_OVERHEAD`: Konštanta pevnej režijnej náročnosti na každú položku.

## Návrh

- Horúce metadáta a studený obsah sú oddelené. Pri vzorkovanom vyradzovaní sa skenuje iba pole metadát (16 bajtov na položku), čím sa znižuje počet chýb cache riadkov.
- Index zabalí 32-bitový hash a 32-bitový slot do jedného `u64`; kľúč sa ukladá iba v obsahu, čím sa predchádza opakovanému kopírovaniu. Lineárne vyhľadávanie s backshift odmazaním zabraňuje hromadeniu hrobkových značiek.
- Obsah ukladá hash kľúča, takže pri vyradzovaní a presúvaní položiek z konca nie je potrebné zn
- Studený štart zdieľa spoločnú tabuľku hustoty len na čítanie. Pre jednotlivé vekové triedy sa podľa potreby alokujú polia pre zásahy, vyradenia a hustoty. Periodický útlm spracúva iba povolené triedy.
- Menšie vyrovnávacie pamäte prechádzajú kandidátov postupne, väčšie vykonávajú náhodný výber; porovnajú sa najviac 256 položiek. Po dosiahnutí nulovej hustoty sa proces zastaví. Pri rozširovaní existujúcej položky sa najprv odstráni zo súboru kandidátov, aby sa zabránilo jej okamžitému vyradeniu.

## Zložitosť

Ak je rozloženie hash hodnôt rovnomerné a dĺžka kľúčov pevná, očakávaný čas dotazu aj odobreania je O(1). Ak jediný zápis vyradí e položiek, očakávaný amortizovaný čas je O(1 + e). Pri dlhších kľúčoch treba započítať aj náklady na hashovanie a porovnávanie; spätné volania, deštrukcie a periodické aktualizácie štatistík tiež ovplyvňujú oneskorenie jednotlivých operácií.

Obsadenosť súvislých polí a indexov úmerne rastie s historickým maximálnym počtom položiek; po ich odobratí sa alokovaná kapacita zachováva. Každé štatistické pole zaberá 16 KiB, takže pri aktivácii všetkých polí vychádza celková veľkosť jednej inštancie na 672 KiB.

Na vzorkovanie sa používa [fastrand](https://crates.io/crates/fastrand), na výpočet hash hodnôt [ihash](https://crates.io/crates/ihash).

## Kontext

V roku 1966 László Bélády navrhol optimálnu stratégiu vyradenia z vyrovnávacej pamäte MIN/OPT: vyradiť položku, ktorá bude prístupná najneskôr. Táto stratégia predpokladá vopred znalosť budúcich požiadaviek a nie je možné ju priamo implementovať.

V roku 2018 Nathan Beckmann a kolegovia publikovali na konferencii NSDI článok [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), v ktorom modelovali vyradenie z vyrovnávacej pamäte ako optimalizačný problém maximalizácie počtu zásahov pri pevnej veľkosti pamäte. Očakávaný počet zásahov odhadli na základe historickej frekvencie prístupu, delenie veľkosťou položky poskytlo hustotu zásahov, podľa ktorej sa určila položka určená na vyradenie.
