# s3fifo

S3-FIFO jednovláknová paměťová mezipaměť odolná vůči znečištění skenováním, s účtováním podle váhy v bytech.

Na základě tří frontové struktury S3-FIFO (fronta small pohlcuje jednorázová sekvenciální skenování, fronta main uchovává často přístupné položky a fronta ghost zaznamenává souhrny položek vyřazených ze small pro umožnění přímého povýšení při opětovném přístupu) při zápisech a vyřazování přísně udržuje celkovou využitou kapacitu v bytech pod stanoveným limitem. Interně využívá jednofázové hashování pro indexování, invazivní dvousměrné fronty a opětovné využití slotů, čímž se vyhýbá duplikování klíčů a opakovanému výpočtu hashů na kritických cestách.

## Příklady použití

```rust
use s3fifo::S3Fifo;

fn main() {
  // Vytvoří mezipaměť s horní hranicí 1000 bajtů (fronta small cca 100 bajtů, fronta main cca 900 bajtů).
  let mut cache = S3Fifo::new(1000);

  // Zapisuje často přístupné položky a pomocí get zvyšuje četnost jejich přístupu.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek pouze načte hodnotu, nezvyšuje četnost přístupu.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Jednorázové sekvenciální skenování zaplní frontu small, aniž by vyřadilo často přístupné položky z fronty main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Rozpočet se při běhu zmenšuje; položky překračující nový limit se okamžitě vyřadí podle nastavené strategie.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Aktivně odstraní položky a vyprázdní mezipaměť.
  let removed = cache.remove(&3);
  println!("removed key 3: {removed:?}");
  cache.clear();
  println!(
    "after clear -> empty: {}, used_byte: {}",
    cache.is_empty(),
    cache.used_byte()
  );
}
```

## Popis rozhraní

- `S3Fifo::new`: Vytvoří instanci mezipaměti s určeným maximálním rozpočtem v bytech (minimální hodnota 1 bajt).
- `max_byte` a `used_byte`: Vrací aktuální horní hranici rozpočtu a počet již použitých bajtů.
- `len` a `is_empty`: Vrací aktuální počet živých položek a informaci, zda je mezipaměť prázdná.
- `set_max_byte`: Dynamicky upraví rozpočet v bytech a okamžitě vyřadí položky překračující nový limit.
- `get` a `peek`: Načte hodnotu z mezipaměti; `get` zvýší počet přístupů, zatímco `peek` nezmění stav vyřazování.
- `insert`: Zapíše nebo přepíše položku s explicitně zadanou `weight_byte`; pokud jedna položka překročí limit, odstraní starý klíč a vrátí `false`.
- `remove` a `clear`: Odstraní zadaný klíč a uvolní odpovídající počet bajtů, nebo vyprázdní všechny položky i záznamy ve frontě ghost.

## Závislosti

- [ihash](https://crates.io/crates/ihash)
