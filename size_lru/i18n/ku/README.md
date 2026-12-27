# size_lru

Objekeyên dirêjahiya guherbar bi buçgeya byte'î cache'î dike. LHD li ser bingeha navberên serdana dawî û rewşa lêketina dîrokî, bersivekên ku lêketina çavdîkirî ji bo her byte'ekê kêmtir e, bi serê xwe jê dike.

Anbarê objektan dikare wê ji bo metadata an parçeyên germ bi kar bîne. Eynî ya cache'ê divê versiyona objektê û cihê parçeyê bigire, da ku piştî nivîsandina li serê xwe naverên kevn neyên xwendin.

## Bikaranîn

Koda tevahî ya ku dikare bikerîne li [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs) tê dîtin.

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Berî jêbirinê, nirxê ku dê were jêbirin dikare bê xwendin
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Jêbirin key={key} val={val}");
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

  // Nivîsekê din bike ku jêbirinê bide destpêkirin
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parametrên Mezinahî

`size` ya `set` hejmara byte'ên ku nirx xwe digire nîşan dide. Cache bi xweber ji bo her tomarkê `ENTRY_OVERHEAD` (96 byte) zêde dike û di buçgeyê de hesab dike.

Heke tomarka tenê bi zêdekirinê bihûre buçgeyê, ew nayê nivîsandin. Ger eynî berê hebe, bersiva kevn tê jêbirin û callback tê destpêkirin.

Buçge tenê giştî hesabkirina bersivekan sînordar dike. Cihê berçavkiriya konteynerê, tabloyên istatîstîkî û belavkirina heap'ê ya nediyar bandorê li qebûna bîrê ya rastîn dike. Dema objektên mezin cache'î dike, dikare li gorî parçejanan hejmar bê kirin, da ku dirêjahiya ji `u32` zêdetir neyê qutkirin.

## Callbackê Jêbirinê

`OnRm` berî valakirinê an jêbirinê tê destpêkirin, bi `cache.peek(key)` nirxê ku dê were jêbirin dikare bê xwendin. Callback tenê referansa cache'ê ya tenê-xwendinê distîne, nikare rewşa cache'ê biguherîne. Nivîsandina li serê xwe ya qebûjkirî callbackê nade destpêkirin.

Dema callbackê neyewaze, `Lhd::new(max)` bikar bînin; callback'a bingehîn `NoOnRm` çalakiyeke zêde nê çêdike.

## Rûber

- `Lhd::new(max)`: Cache bi buçgeya byte'ya diyarkirî çêdike.
- `Lhd::with_on_rm(max, on_rm)`: Cache bi callbackê valakirinê çêdike.
- `get(&mut self, key)`: Nirxê dixwîne û istatîstîka lêketan nû dike.
- `peek(&self, key)`: Nirxê dixwîne, lê istatîstîka lêketan nû nake.
- `set(&mut self, key, val, size)`: Bersivê dinivîse an nû dike, dema ku bihûre buçgeyê jê dike.
- `rm(&mut self, key)`: Bi eynî jê dike.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Buçgeya byte'ya dinêre an bi awayê dinamîk rast dike (dema qutkirinê bi awayekî LHD jê dike û `OnRm` dide destpêkirin), hejmara bersivekan dinêre û ka vala ye.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Nimûne-girtina bîra vala ya pir-platform (Linux cgroup v2 û `/proc/meminfo` bi hev re dixebite, macOS `host_statistics64` dixwîne) û kontrolerê adaptîf ê guherandina qebûjê bi sînorên jorîn û jêrîn, belavkirina wekhev a parçeyan û hêlîsa derbê.
- `SizeLru`: Rûbera giştî ya cache'ê, `Lhd` û `NoCache` her du jî hatine bicîhanîn.
- `NoCache`: Cache ya bê-çalakî, di koda genamî de cache'ê digire an wekî bingeh tê bikaranîn.
- `ENTRY_OVERHEAD`: Domdara zêdekirina berdest ji bo her tomarkê.

## Dizayn

- Metadata ya germ û nûbara sar ji hev veqetandin. Dema jêbirina bi nimûne-girtinê, tenê dîwarên metadata'yê bi 16 byte ji bo her tomarkê tê skenkirin, ne-lêdana rêzika cache'ê kêm dike.
- Îndex hash-a 32-bit û slot-a 32-bit di `u64`-yek de kom dike, eynî tenê di nûbarê de tê parastin, kopiyekirina dubare tê xwestin. Lûtkeyên xêzikî bi jêbirina paşîn re têne bikaranîn, komkirina biraşanan tune ye.
- Nûbar nirxa hash-a eyniyê diparêze, dema jêbirinê û guhertina bersiva dawî rêya objektan ji nû ve nayê skenkirin.
- Dema destpêka sar, tabloya tîrbûna tenê-xwendinê tê parvekirin. Her komkariya temenê li gorî hewceyê dîwarên lêketin, jêbirin û tîrbûnê belav dike. Kêmbûna perîodîk tenê komkariyên çalakîkî dixwîne.
- Cache'ya biçûk bernameya navberkan dike, cache'ya mezin nimûne-girtina bêhûn dike, herî zêde 256 bersivekan bi hev re diqewand. Dema ku tîrbûna sifirê tê dîtin, bihêle. Dema bersiva hebe mezin dike, berê ji koma navberkan derdixe, da ku neyê jêbirina rastûrast.

## Kompleksîte

Dema hash bi awayekî wekhev belav be û dirêjahiya eynî sabît be, dema çavkaniya xwestinê ji bo pirsînê û valakirinê O(1) e. Nivîsandinek ku e bersivekên jê dixe, dema çavkaniya berfireh O(1 + e) e. Eyniyên dirêj hewceyê hevkêşîna hash û berhevkirinê jî hewce ne, callback, qutkirin û nûbûna perîodîk a istatîstîk jî bandorê li derengiya yekcarî dike.

Dîwarên xêzkî û îndex qebûj ji hejmara lûtkeya dîrokî ya bersivekan ve girêdayî ye, piştî valakirinê qebûj tê parastin. Her dîwara istatîstîkî 16 KiB digire, dema ku hemû çakin in, ji bo her nimûneyekê bi giştî 672 KiB e.

Bi [fastrand](https://crates.io/crates/fastrand) nimûne-girtinê, bi [ihash](https://crates.io/crates/ihash) hesabkirina hash.

## Paşgeh

Di sala 1966 de, László Bélády stratejiya herî baş a jêbirina cache MIN/OPT pêşniyar kir: bersiva ku di ewrê herî dûr de tê serdan jê bixe. Ev stratejî hewceyê zanîna pirsên ewrê ye, nikare rasterast were bicîhanîn.

Di sala 2018 de, Nathan Beckmann û yên din li NSDI [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) belav kirin, jêbirina cache wekî problemê baştirkirina lûtkeya lêketin di bîra sabît de modelkirine, bi serdanên dîrokî lêketina çavdîkirî texmîn dike, paşê li mezinahiya bersivê dabeş dike da ku tîrbûna lêketan werst xist, û li gorî wê bersiva jêbirinê hilbijêre.
