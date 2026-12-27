# size_lru

Kachíruje proměnně dlouhé objekty podle bytového rozpočtu. LHD na základě nedávných intervalů mezi přístupy a historických údajů o zásazích prioritně odstraňuje položky s nižším očekávaným počtem zásahů na byte.

Úložiště objektů lze s ním používat ke kachírování metadat nebo často přístupných fragmentů. Klíč kachíru by měl obsahovat verzi objektu a umístění fragmentu, aby se po přepsání zabránilo načtení starého obsahu.

## Použití

Kompletní funkční kód naleznete v [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Před odstraněním lze přečíst hodnotu, která bude odebrána
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Odstraněno key={key} val={val}");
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

  // Napsáním další položky spustíte odstranění
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parametry velikosti

Pole `size` u metody `set` udává počet bajtů zabíraných samotnou hodnotou. Mezipaměť automaticky přidá k každému záznamu pevné náklady `ENTRY_OVERHEAD` (96 bajtů) a zahrne je do rozpočtu.

Pokud záznam včetně nákladů přesahuje rozpočet, nezapsá se. Pokud klíč již existuje, stará položka se odstraní a vyvolá se zpětné volání.

Rozpočet omezuje pouze celkovou vykazovanou hodnotu položek. Rezervovaná kapacita kontejneru, statistické tabulky a nevykázané alokace v kódu ovlivňují skutečnou spotřebu paměti. Při ukládání velkých objektů lze vykazovat v segmentech, aby se předešlo oříznutí délky přesahující rozsah `u32`.

## Zpětné volání při vyřazování

`OnRm` se vyvolá před odstraněním nebo vyřazením; hodnotu před odebráním lze přečíst přes `cache.peek(key)`. Zpětné volání dostane pouze čtenou referenci na mezipaměť a nemůže měnit její stav. Přepsání v rámci rozpočtu zpětné volání nevyvolá.

Pokud zpětné volání není potřeba, použijte `Lhd::new(max)`; výchozí zpětné volání `NoOnRm` nevykonává žádné akce.

## Rozhraní

- `Lhd::new(max)`: vytvoří mezipaměť s daným rozpočtem v bajtech.
- `Lhd::with_on_rm(max, on_rm)`: vytvoří mezipaměť se zpětným voláním při odstranění.
- `get(&mut self, key)`: načte hodnotu a aktualizuje statistiku tref.
- `peek(&self, key)`: načte hodnotu bez aktualizace statistiky tref.
- `set(&mut self, key, val, size)`: zapíše nebo aktualizuje položku; při překročení rozpočtu vyřadí další položky.
- `rm(&mut self, key)`: odebere položku podle klíče.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: zobrazení nebo dynamické úpravy rozpočtu v bajtech (při zmenšení se okamžitě vyřazuje podle LHD a vyvolá se `OnRm`); zobrazení počtu položek a toho, zda je mezipaměť prázdná.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: platformně nezávislé vzorkování volné paměti (Linux kombinuje cgroup v2 s `/proc/meminfo`, macOS čte `host_statistics64`) a adaptivní kontroler úpravy kapacity s omezením na horní a dolní hranici, rovnoměrným rozdělením segmentů a hysterézou proti oscilacím.
- `SizeLru`: obecné rozhraní mezipaměti, implementované jak pro `Lhd`, tak pro `NoCache`.
- `NoCache`: mezipaměť s nulovou operací, slouží k vypnutí mezipaměti v generickém kódu nebo jako výchozí referenční bod.
- `ENTRY_OVERHEAD`: konstanta pevných nákladů na každý záznam.

## Navržení

- Horké metadaty jsou odděleny od chladné datové části. Při vzorkování pro vyřazování se prohledává pouze pole metadat s krokem 16 bajtů na položku, což snižuje nesoulady cache řádků.
- Index balí 32bitový hash a 32bitovou pozici do jednoho `u64`; klíč se uchovává pouze v datové části, čímž se předejde duplicím. Lineární probírání s posunem záznamů eliminuje hromadení hrobek.
- Datová část ukládá hash klíče, takže při vyřazování i přesunu koncové položky není třeba znovu procházet cestu objektu.
- Při chladném startu se sdílí čtená tabulka hustoty. Pole tref, vyřazení a hustoty se pro jednotlivé vekové kategorie alokují podle potřeby. Periodický rozpad zpracovává pouze aktivované kategorie.
- Malá mezipaměť projde kandidáty postupně, velká mezipaměť používá náhodné vzorkování; maximum srovnání je 256 položek. Při detekci nulové hustoty se ukončí. Při rozšíření stávající položky se nejprve vyjme z množiny kandidátů, aby se předešlo jejímu okamžitému vyřazení.

## Složitost

Při rovnoměrném rozložení hashe a fixes délkě klíčů je očekávaný čas dotazu i odstranění O(1). Zápis vyřazující e položek má očekávaný amortizovaný čas O(1 + e). U dlouhých klíčů je nutno zahrnout i náklady hashe a srovnávání; zpětná volání, destruktory a periodické aktualizace statistik ovlivňují jednokrokovou latenci.

Souvislá pole a index zabírají kapacitu úměrnou historickému maximu počtu položek; kapacita se po odstranění neuvolňuje. Každé statistické pole zabírá 16 KiB; při plném zapojení vyjde jedna instance na 672 KiB celkem.

Závisí na [fastrand](https://crates.io/crates/fastrand) pro vzorkování a [ihash](https://crates.io/crates/ihash) pro výpočet hashe.

## Kontext

V roce 1966 navrhl László Bélády optimální strategii vyřazování z mezipaměti MIN/OPT: vyřadit položku, která bude vyhledána nejpříště. Strategie vyžaduje znát budoucí požadavky a nelze ji přímo implementovat.

V roce 2018 publikovali Nathan Beckmann a kolegové v NSDI článek [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), který modeluje vyřazování z mezipaměti jako optimalizační úlohu maximalizace počtu tref při fixní paměti. Očekávaný počet tref se odhaduje z historických přístupů; vydělením velikosti položky dostane se hustota tref, podle níž se vybírá vyřazovaná položka.
