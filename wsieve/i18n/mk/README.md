# wsieve

Компактен кеш со двојни ограничувања (број на ставки и вкупна тежина), заснован на алгоритмот за отфрлање SIEVE (NSDI 2024), со поддршка за `no_std` и `alloc`.

Внатрешно се користи една верига на слотови за чување на клучеви, вредности, тежини, ознаки за пристап и врски на низата, во комбинација со `HashTable<u32>` од [hashbrown](https://crates.io/crates/hashbrown) и `IHasher` од [ihash](https://crates.io/crates/ihash) за индексирање на слотовите. Секој клуч се чува само еднаш; погодок при читање само ја поставува ознаката `visited`, без да ги поместува јазлите на верижната листа; курсорот за отфрлање `hand` скенира од најстарата кон најновата страна, давајќи втора шанса на посетените ставки.

## Перформансен тест

Околината за тестирање е Apple M2 Max, со профилот `bench` (оптимизирање при целосно линкување), споредувајќи двосмерна верижна листа LRU со истата основна хеш табела, под Zipf распределба (простор на клучеви осум пати поголем од капацитетот, двесте илјади операции).

- Капацитет 4096, максимална тежина 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), stopa na promašaji 23,39%
  - LRU: 11,84 ns/op (84,44 Mops/s), stopa na promašaji 26,88%
  - Сооднос на времетраење: 1,00×, stopa na promašaji namalena za 3,49 procentni punkti
- Капацитет 16384, максимална тежина 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), stopa na promašaji 24,42%
  - LRU: 12,36 ns/op (80,90 Mops/s), stopa na promašaji 25,40%
  - Кофициент на забрзување: 1,06×, стапката на промашувања намалена за 0,98 процентни поени

## Karakteristiki

- Строго се одржуваат двете инваријанти: `len() <= max_entry()` и `weight() <= max_weight()`
- Конструкторот одбива нулти лимити и лимит на ставки над `u32::MAX`; пишувањето или ажурирањето одбива тежина над `max_weight`, а при неуспех не се менува постоечката кеш-состојба.
- Патот на погодок нема преуредување на поврзани листи и нема дополнително доделување на кучето; поддржува барање со позајмен клуч.
- Понудува повик за пишување `insert_on_evict` кој го избегнува доделувањето на `Vec` во патот со чест елиминирање.
- Поддржува ставки со нула тежина, сепак ограничени со лимитот на ставки.
- Меморијата се повторно користи преку поврзана листа на слободни слотови; `shrink_to_fit` ги враќа празните слотови на крајот и го компресира индексот.
- Целосно безбедна Rust реализација, без `unsafe`.

## Пример за користење

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Се означува page:1 како посетен; при скенирање за елиминација му се дава втора шанса.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // По вметнување на page:4, вкупната тежина ја надминува границата (1200 > 1024), се елиминира непосетениот page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Пишување над границата на тежина ќе биде одбиено и нема да ги промени постоечите ставки.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Опис на интерфејсот

- `WSieve`: основен кеш
  - Конструкција и состојба: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Барања: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Пишување и бришење: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: резултат на `insert`, вклучувајќи `replaced` и `evicted_li`
- `Iter`: итератор што ги минува резидентните ставки од најнови кон најстари, без да ги менува ознаките за пристап
- `Error`: enum на грешки (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), ги имплементира `Display` и `core::error::Error`
