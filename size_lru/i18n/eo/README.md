# size_lru

Kaŝu variabilongajn objektojn laŭ bajta buĝeto. LHD, fone al lastaj alirointervaloj kaj historiaj trafoj, priorize forigas registrojn kun malaltaj atendataj trafoj per baje.

Objektstoko povas uzi ĝin por kaŝi metadatumojn aŭ varmajn fragmentojn. La kaŝŝlosiloj devus enhavi la objekto-version kaj fragmentan pozicion, por eviti, ke post kovra skribo oni legas malnovan enhavon.

## Uzado

Kompleta rulsebla kodo troviĝas ĉe [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Oni povas legi la valoron, kiu estos forigita, antaŭ forigo
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("forigita key={key} val={val}");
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

  // Skribu alian eniron por ekigi forigon
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Grando

La `size` de `set` indikas la nombron da bajtoj okupitaj de la valoro mem. La kaŝo aŭtomate aldonas fiksan `ENTRY_OVERHEAD` (96 bajtoj) por ĉiu registro kaj inkluzivas ĝin en la buĝeton.

Se singula registro kun sia superŝarĝo superas la buĝeton, ĝi ne estas skribita. Se la ŝlosilo jam ekzistas, la malnova registro estas forigita kaj la vokiĝo ekas.

La buĝeto limas nur la suman registritan kvanton. Rezervita spaco, statistikaj tabeloj kaj neanonsitaj duontaj alokioj influas la reale uzitan memoron. Kaŝante grandajn objektojn, oni povas taksi laŭ fragmentoj por eviti trunkecon de longoj super la `u32`-intervalo.

## Forigovokiĝo

`OnRm` ekas antaŭ forigo aŭ forigado. Per `cache.peek(key)` oni povas legi la valoron, kiu estos forigita. La vokiĝo ricevas nur legindan referencon al la kaŝo; ĝi ne povas modifi la kaŝŝtaton. Postkovra skribo, kiu enkaŝeblas, ne ekigas la vokiĝon.

Se vokiĝo ne bezonas, uzu `Lhd::new(max)`; la defaŭta vokiĝo `NoOnRm` ne faras pliajn agojn.

## Interfaco

- `Lhd::new(max)`: kreas kaŝon kun la indikita bajta buĝeto.
- `Lhd::with_on_rm(max, on_rm)`: kreas kaŝon kun forigovokiĝo.
- `get(&mut self, key)`: legas la valoron kaj ĝisdatigas la trafstatistikon.
- `peek(&self, key)`: legas la valoron sen ĝisdatigi la trafstatistikon.
- `set(&mut self, key, val, size)`: skribas aŭ ĝisdatigas la registran; forigas, kiam la buĝeto superas.
- `rm(&mut self, key)`: forigas laŭ ŝlosilo.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: rigardas aŭ dinamike adaptas la bajtan buĝeton (ŝrumpado tuje forigas laŭ LHD kaj ekigas `OnRm`), rigardas la nombron da registroj kaj ĉu malplena.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: tra-ŝistema libera memora provprendo (Linux kombinas cgroup v2 kaj `/proc/meminfo`; macOS legas `host_statistics64`) kaj adaptaŝanĝa kontrolilo kun supraj kaj malsupraj limoj, egala fragmenta distribuo kaj histeriza antaŭŝokigo.
- `SizeLru`: la ĝenerala kaŝ-interfaco; `Lhd` kaj `NoCache` ambaŭ ĝin implementas.
- `NoCache`: senaga kaŝo; uzeblas por malŝalti kaŝadon en ĝenerala kodo kiel bazlinio.
- `ENTRY_OVERHEAD`: la fiksa superŝarĝa konstanto por ĉiu registro.

## Desegno

- Varma metadatumo kaj malvarma ŝarĝo estas apartigitaj. Dum forigado per provprendo oni taksas nur la metadatumaran tablon (16 bajtoj per registro), por redukti kaŝliniomankojn.
- La indekso paketegas 32-bitan haŝon kaj 32-bitan fosaĵon en unu `u64`; la ŝlosiloj estas stokitaj nur en la ŝarĝo, evitante ripetan kopiadon. Linea esplorado kun malantaŭen-ŝovanta forigo evitas tombeletamasigon.
- La ŝarĝo konservas la haŝvaloron de la ŝlosilo, do forigado kaj movo de finaj registroj ne postulas denovan taksadon de objektopoj.
- Malvarma komenco dividas legindan densecan tablon. Ĉiu aĝoklaso allokas trafajn, forigajn kaj densecajn tabelojn laŭ bezono. Perioda malaktivaĝo tratas nur aktivigitajn klasojn.
- Malgrandaj kaŝoj travagas kandidatojn; grandaj kaŝoj provprenas hazarde, kompareante maksimume 256 registrojn. Oni ĉesas ĉe nula denseco. Grandigante ekzistantan registran, oni unue forigas ĝin el la kandidaĵa aro, por eviti tujan forigon.

## Komplekseco

Kiam la haŝa distribuo estas uniforma kaj la ŝlosilolongo fiksa, la atenda tempo por serĉo kaj forigo estas O(1). Se unu skribo forigas e registrojn, la atenda amortizita tempo estas O(1 + e). Longaj ŝlosiloj postulas ankaŭ haŝan kaj komparan koston; vokiĝoj, detruoj kaj periodaj statistikaj ĝisdatigoj ankaŭ influas la unuopecan latencon.

Kontinuaraj tabeloj kaj indeksoj estas proporcionaj al la historia pinto de registroj; kapacito restas post forigo. Ĉiu statistikara tablo okupas 16 KiB; ĉiuj aktivigitaj, totalas 672 KiB per ekzemplo.

Dependas de [fastrand](https://crates.io/crates/fastrand) por provprendo kaj [ihash](https://crates.io/crates/ihash) por haŝado.

## Fono

En 1966, László Bélády proponis la optiman kaŝforigan strategion MIN/OPT: forigi la registran, kiu estos alirita plej malfrue en la estontecon. Tiu strategio postulas antaŭscion pri estontaj petoj kaj ne povas esti rekte realigita.

En 2018, Nathan Beckmann kaj aliaj publikigis [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) en NSDI, modeligante kaŝforigon kiel optimitan problemon por maksimigi trafnombron ĉe fiksa memoro, taksante atendantajn trafojn per historiaj aliroj, kaj dividante per la registragrade por akiri trafdensecon, laŭ kiu la forigenda registro estas elektita.
