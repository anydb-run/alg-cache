# size_lru

Emmagatzemar en memòria cau objectes de longitud variable segons un pressupost de bytes. LHD prioritza l'eliminació de les entrades amb un nombre esperat d'encerts per byte més baix, basant-se en els intervals d'accés recents i l'històric d'encerts.

L'emmagatzematge d'objectes pot utilitzar-lo per emmagatzemar en memòria cau metadades o fragments amb més accés. Les claus de la memòria cau haurien d'incloure la versió de l'objecte i la ubicació del fragment, per evitar que, després d'una escriptura de substitució, es llegeixi contingut antic.

## Ús

El codi complet i executable es troba a [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Abans de l'eliminació, es pot llegir el valor que s'eliminarà
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Eliminació: key={key} val={val}");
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

  // Escriu una entrada nova que desencadena l'eliminació
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Paràmetres de mida

El paràmetre `size` de `set` indica el nombre de bytes que ocupa el valor mateix. La memòria cau afegeix automàticament a cada registre un cost fix d'`ENTRY_OVERHEAD` (96 bytes) i el compta dins del pressupost.

Si un sol registre, inclòs el cost addicional, supera el pressupost, no s'escriu. Si la clau ja existeix, s'elimina l'entrada antiga i es desencadena el callback.

El pressupost només limita el total comptabilitzat de les entrades. L'espai reservat pel contenidor, les estadístiques i les assignacions de pila no declarades afecten l'ús real de memòria. Quan es memoitzen objectes grans, es pot facturar per fragments per evitar truncar longituds que superin l'abast de `u32`.

## Callback d'eliminació

`OnRm` es desencadena abans de suprimir o expulsar una entrada; es pot llegir el valor que s'eliminarà mitjançant `cache.peek(key)`. El callback rep només una referència de lectura de la memòria cau i no pot modificar-ne l'estat. Les escriptures de substitució dins la capacitat no desencadenen el callback.

Si no cal cap callback, utilitzeu `Lhd::new(max)`; el callback predeterminat `NoOnRm` no executa cap acció addicional.

## Interfície

- `Lhd::new(max)`: crea una memòria cau amb el pressupost de bytes especificat.
- `Lhd::with_on_rm(max, on_rm)`: crea una memòria cau amb un callback d'eliminació.
- `get(&mut self, key)`: llegeix el valor i actualitza les estadístiques d'encerts.
- `peek(&self, key)`: llegeix el valor sense actualitzar les estadístiques d'encerts.
- `set(&mut self, key, val, size)`: escriu o actualitza una entrada i, si se supera el pressupost, n'elimina altres.
- `rm(&mut self, key)`: elimina l'entrada corresponent a la clau.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: consulten o ajusten dinàmicament el pressupost de bytes (en reduir-lo, s'eliminen entrades immediatament segons LHD i es desencadena `OnRm`); també indiquen el nombre d'entrades i si la memòria cau està buida.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: mostreig de memòria lliure entre plataformes (a Linux, combina cgroup v2 i `/proc/meminfo`; a macOS, llegeix `host_statistics64`) i un controlador adaptatiu d'ajust de capacitat amb límits inferior i superior, repartiment equitatiu entre fragments i amortiment per evitar oscil·lacions.
- `SizeLru`: interfície genèrica de memòria cau, implementada tant per `Lhd` com per `NoCache`.
- `NoCache`: memòria cau d'operació nul·la; permet desactivar la memòria cau en codi genèric o servir de línia de base.
- `ENTRY_OVERHEAD`: constant del cost fix per registre.

## Disseny

- Les metadades càlides i les càrregues fredes es mantenen separades. Durant l'eliminació per mostreig només s'escaneja una matriu de metadades de 16 bytes per entrada, la qual cosa redueix els errors de línia de memòria cau.
- L'índex empaqueta un hash de 32 bits i una ranura de 32 bits en un únic `u64`; les claus es guarden només a la càrrega útil, evitant clonacions repetides. La prospecció lineal, combinada amb l'eliminació per desplaçament cap enrere, evita l'acumulació d'enterraments.
- La càrrega útil guarda el hash de la clau, de manera que, en eliminar o moure entrades de l'extrem, no cal tornar a escanejar la ruta de l'objecte.
- En l'arrencada en fred es comparteix una taula de densitat de només lectura. Cada categoria d'edat assigna, segons calgui, matrius d'encerts, eliminacions i densitat. La disminució periòdica només afecta les categories activades.
- Les memòries cau petites recorren les candidatures; les grans fan mostreig aleatori i comparen com a màxim 256 entrades. Es pot aturar tan bon punt es troba una densitat nul·la. En ampliar una entrada existent, primer es treu del conjunt de candidatures per evitar que sigui eliminada immediatament.

## Complexitat

Quan la distribució dels hashes és uniforme i la longitud de les claus és fixa, el temps esperat de consulta i supressió és O(1). Si una escriptura elimina e entrades, el temps amortitzat esperat és O(1 + e). Les claus llargues calen també considerar-ne el cost de hash i comparació; els callbacks, la desinicialització i les actualitzacions periòdiques d'estadístiques també afecten la latència de cada operació.

L'ús de la matriu contínua i de l'índex és proporcional al nombre màxim d'entrades registrat fins aleshores; després de l'eliminació, es conserva la capacitat. Cada matriu estadística ocupa 16 KiB; quan totes estan activades, cada instància ocupa un total de 672 KiB.

Depèn de [fastrand](https://crates.io/crates/fastrand) per al mostreig i d'[ihash](https://crates.io/crates/ihash) per calcular els hashes.

## Context

L'any 1966, László Bélády va proposar l'estratègia òptima d'eliminació de memòria cau MIN/OPT: eliminar l'entrada que no s'utilitzarà durant més temps en el futur. Com que aquesta estratègia requereix conèixer les sol·licituds futures, no es pot implementar directament.

L'any 2018, Nathan Beckmann i altres autors van publicar a NSDI [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), on modelaven l'eliminació de memòria cau com un problema d'optimització per maximitzar el nombre d'encerts amb una quantitat fixa de memòria: estimaven el nombre esperat d'encerts a partir de l'històric d'accés, el dividien per la mida de l'entrada per obtenir-ne la densitat d'encerts i, a partir d'aquesta, seleccionaven l'objecte a eliminar.
