# s3fifo

Jednovláknová pamäťová vyrovnávacia pamäť S3-FIFO s odolnosťou voči kontaminácii skenovaním a rozpočítaním podľa hmotnosti bajtov.

Na základe trojradovej štruktúry S3-FIFO (rad small absorbuje jednorazové sekvenčné skenovanie, rad main uchováva často navštevované položky a rad ghost zaznamenáva zhrnutia položiek vyrazených z radu small, aby umožnil priamy postup pri opätovnom prístupe), sa pri zápise a vyraďovaní prísne zabezpečuje, aby celkové využitie bajtov neprekročilo stanovený limit. Interné riešenie využíva jednorazové hashovacie indexovanie, invazívny obojsmerný zoznam a opätovné využitie slotov, čím sa eliminuje klonovanie kľúčov a opakované hashovanie na kritických cestách.

## Príklad použitia

```rust
use s3fifo::S3Fifo;

fn main() {
  // Vytvorí sa vyrovnávacia pamäť s hornou hranicou 1000 bajtov (rad small približne 100 bajtov, rad main približne 900 bajtov).
  let mut cache = S3Fifo::new(1000);

  // Zapíšu sa často navštevované položky a pomocou get sa zvýši frekvencia ich prístupu.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek iba načíta hodnotu a nezvýši frekvenciu prístupu.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Jedno sekvenčné skenovanie zaplní rad small bez vyraďovania často navštevovaných položiek z radu main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Počas prevádzky sa zmenší rozpočet; položky, ktoré ho prekročia, sa okamžite vyrazia podľa stratégie.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Položky sa aktívne odstránia a vyrovnávacia pamäť sa vyprázdni.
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

## Popis rozhrania

- `S3Fifo::new`: Vytvorí inštanciu vyrovnávacej pamäte s určeným maximálnym rozpočtom v bajtoch (dolná hranica je 1 bajt).
- `max_byte` a `used_byte`: Vráti aktuálnu hornú hranicu rozpočtu a počet už použitých bajtov.
- `len` a `is_empty`: Vráti aktuálny počet existujúcich položiek a informáciu, či je pamäť prázdna.
- `set_max_byte`: Dynamicky upraví rozpočet v bajtoch a okamžite vyrazí položky, ktoré ho prekročia.
- `get` a `peek`: Načíta hodnotu z vyrovnávacej pamäte; `get` zvýši počítadlo frekvencie, zatiaľ čo `peek` nezmení stav vyraďovania.
- `insert`: Zapíše alebo prepíše položku podľa explicitne zadaného `weight_byte`; ak jednotlivá položka prekročí limit, starý kľúč sa odstráni a vráti sa `false`.
- `remove` a `clear`: Odstráni zadaný kľúč a uvoľní príslušný počet bajtov, alebo vymaže všetky položky aj záznamy v rade ghost.

## Závislosti

- [ihash](https://crates.io/crates/ihash)
