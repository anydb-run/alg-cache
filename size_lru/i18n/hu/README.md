# size_lru

Byte-alapú költségkerettel változó hosszúságú objektumok gyorstárolása. Az LHD a legutóbbi hozzáférési intervallumok és a korábbi találati arányok alapján prioritást ad azoknak a bejegyzéseknek az elhagyásánál, amelyek byte-onként várható találati száma alacsonyabb.

Objektumtárolóknál alkalmazható metaadatok vagy forró darabok gyorstárolására. A gyorstároló kulcsának tartalmaznia kell az objektum verzióját és a darab pozícióját, hogy felülírás után ne olvassanak elavult tartalmat.

## Használat

Teljes, futtatható kód: [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Az elhagyás előtt beolvasható az eldobandó érték
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Eltávolítás: key={key} val={val}");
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

  // Egy újabb írás beindítja az elhagyást
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Méret-paraméter

A `set` `size` paramétere az érték által foglalt byte-számot jelöli. A gyorstároló minden bejegyzéshez automatikusan hozzáad egy fix `ENTRY_OVERHEAD` (96 byte) díjat, amelyet a költségkeretbe számol.

Ha egy bejegyzés a díjjal együtt meghaladja a költségkeretet, nem lesz beírva. Ha a kulcs már létezik, az régi bejegyzés eltávolításra kerül, és a visszahívás lefut.

A költségkeret csak a bejegyzések könyvelési összegét korlátozza. A konténer tartományfenntartása, a statisztikai táblák és a bejelentetlen heap-allokációk befolyásolják a tényleges memóriafoglalást. Nagy objektumok gyorstárolásánál darabonkénti díjszabás ajánlott, hogy elkerüljük a `u32` határát meghaladó hosszak csonkítását.

## Elhagyási visszahívás

Az `OnRm` törlés vagy elhagyás előtt fut le, és `cache.peek(key)`-szel olvasható ki az eldobandó érték. A visszahívás csak read-only gyorstároló-referenciát kap, nem módosíthatja a gyorstároló állapotát. A befogadható felülírás nem vált ki visszahívást.

Ha nincs szükség visszahívásra, a `Lhd::new(max)` használható; az alapértelmezett `NoOnRm` visszahívás nem hajt végre plusz műveletet.

## Interfész

- `Lhd::new(max)`: byte-alapú költségkeretű gyorstároló létrehozása.
- `Lhd::with_on_rm(max, on_rm)`: törlési visszahívással rendelkező gyorstároló létrehozása.
- `get(&mut self, key)`: érték olvasása és találati statisztika frissítése.
- `peek(&self, key)`: érték olvasása találati statisztika frissítése nélkül.
- `set(&mut self, key, val, size)`: bejegyzés írása vagy frissítése; költségkeret-túllépésnél elhagyás.
- `rm(&mut self, key)`: kulcs alapján törlés.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: byte-költségkeret lekérdezése vagy dinamikus módosítása (szűkítéskor azonnal LHD-alapú elhagyás és `OnRm` kiváltás), bejegyzésszám és üresség lekérdezése.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: platformfüggetlen szabadmemória-mintavételezés (Linux: cgroup v2 és `/proc/meminfo` együttes használata, macOS: `host_statistics64` olvasása) és alsó- és felső korlátos szorítással, darabonkénti egységes elosztással és hysteresis-alapú rángásmentességgel rendelkező adaptív méretvezérlő.
- `SizeLru`: általános gyorstároló-interfész, amelyet a `Lhd` és a `NoCache` is implementál.
- `NoCache`: üresművelet-gyors tároló, amellyel generikus kódban lezárható a gyorstárolás vagy baseline-ként használható.
- `ENTRY_OVERHEAD`: bejegyzésenkénti fix felhasználatot jelölő konstans.

## Tervezet

- Forró metaadatok és hideg terhelés szétválasztása. Minta-alapú elhagyásnál csak a 16 byte/bejegyzés méretű metaadattömböt pucoljuk, csökkentve a cache-line hibákat.
- Az index 32 bites hash-értéket és 32 bites pozíciót csomagol egy `u64`-be; a kulcs kizárólag a terhelésben tárolt, elkerülve a felesleges másolást. Lineáris probe és hátrahúzó törlés, tombstone-accumuláció nélkül.
- A terhelés a kulcs hash-értékét tárolja, így elhagyáskor vagy a végbejegyzések áthelyezésekor nem kell újra végigpucolni az objektum-útvonalat.
- Hideg indításkor közös read-only sűrűségi tábla áll rendelkezésre. Az életkor-kategóriák találati, elhagyási és sűrűségi tömbjeit igény szerint allokaláljuk. A ciklikus elhalványítás csak az aktív kategóriákat feldolgozza.
- Kicsi gyorstároló esetén a jelölteket végigiteráljuk, nagy gyorstároló esetén véletlenszerű mintavételezéssel dolgozunk, legfeljebb 256 bejegyzés összehasonlításával. Zérus sűrűség elérésekor azonnal leállhat. Létező bejegyzés bővítésekor előbb kiveszük a jelöltkből, hogy ne legyen azonnal elhagyva.

## Bonyolultság

Egyenletes hash-eloszlás és fix kulcshossz esetén a lekérdezés és törlés várható ideje O(1). Egy írás e bejegyzés elhagyásánál a várható amortizált idő O(1 + e). Hosszú kulcsoknál a hash-olás és összehasonlítás költségeit is figyelembe kell venni; a visszahívások, destruktorok és a ciklikus statisztika-frissítések szintén befolyásolják az egyes műveletek késését.

A lineáris tömbök és az index foglalt területe a történelmi csúcsbejegyzésszámmal arányos; törlés után a kapacitás megmarad. Minden statisztikai tömb 16 KiB, teljes engedéllyel példányonként összesen 672 KiB.

Függőségek: [fastrand](https://crates.io/crates/fastrand) mintavételezéshez, [ihash](https://crates.io/crates/ihash) hash-számításhoz.

## Háttér

1966-ban László Bélády bemutatta a MIN/OPT optimális gyorstároló-elhagyási stratégiát: a jövőben a legtovább nem hozzáférzett bejegyzés elhagyása. Ez a stratégia a jövőbeli kéréseket ismerni kell, így közvetlenül megvalósíthatatlan.

2018-ban Nathan Beckmann és társai az NSDI-n megjelent [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) dolgozatban a gyorstároló-elhagyást rögzített memóriában a találati szám maximalizálásaként modellezik: a korábbi hozzáférések alapján becslikzik a várható találati számot, ezt elosztják a bejegyzés méretével, és a kapott találati sűrűség alapján választják az elhagyandó objektumot.
