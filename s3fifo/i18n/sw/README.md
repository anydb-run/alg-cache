# s3fifo

Kakoshi ya kumbukumbu ya utiririshaji mmoja ya S3-FIFO, inayopinga uchafuzi wa ukaguzi na kuhesabu gharama kwa uzani wa baiti.

Inategemea muundo wa orodha tatu za S3-FIFO (orodha ya small inachukua ukaguzi wa mfuatano wa mara moja, orodha ya main inahifadhi vipengele maarufu vya marudio mengi, orodha ya ghost inarekodi muhtasari wa vipengele vilivyotolewa kutoka small ili kuruhusu kuendeleza moja kwa moja baada ya kufikiwa tena), na kudhibiti kwa ukali matumizi ya jumla ya baiti ili yazipite kikomo wakati wa kuandika na kutoa. Ndani hutumia fahirisi ya hashi mara moja, orodha ya pande mbili ya kuingia moja kwa moja, na kurejesha matumizi ya nafasi, kama ilivyo kuepuka kunakili ufunguo na kukokotoa hashi tena kwenye njia maarufu.

## Mfano wa matumizi

```rust
use s3fifo::S3Fifo;

fn main() {
  // Unda kakoshi yenye kikomo cha baiti 1000 (orodha ya small ni takribani baiti 100, orodha ya main ni takribani baiti 900).
  let mut cache = S3Fifo::new(1000);

  // Andika vipengele maarufu na kupandisha marudio ya ufikiaji kwa kutumia `get`.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // `peek` husoma thamani tu, isipongeza marudio ya ufikiaji.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Ukaguzi mmoja wa mfuatano unajaza orodha ya small bila kutoa vipengele maarufu kutoka main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Punguza bajeti wakati wa uendeshaji; sehemu inayozidi itaondolewa mara moja kwa mujibu wa sera.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Ondoa vipengele kwa makusidi na kutafuna kakoshi.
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

## Maelezo ya kiolesura

- `S3Fifo::new`: Unda mfano wa kakoshi wenye bajeti ya juu kabisa ya baiti iliyowekwa (kikomo cha chini ni baiti 1).
- `max_byte` na `used_byte`: Angalia kikomo cha sasa cha bajeti na idadi ya baiti zilizotumiwa.
- `len` na `is_empty`: Angalia idadi ya vipengele vinavyobaki na hali ya utupu.
- `set_max_byte`: Rekebisha bajeti ya baiti kwa njia ya kigeuzo na uondoe mara moja vipengele vinavyozidi.
- `get` na `peek`: Soma thamani ya kakoshi; `get` huongeza hesabu ya marudio, huku `peek` isiyobadilisha hali ya uondoaji.
- `insert`: Andika au kufunika kipengele kwa `weight_byte` iliyowekwa wazi; ikiwa kipengele kimoja kinazidi kikomo, ufunguo cha zamani huondolewa na kurudisha `false`.
- `remove` na `clear`: Ondoa ufunguo ulioelezwa na kurejesha hesabu ya baiti, au tafuna vipengele vyote pamoja na rekodi za ghost.

## Utegemezi

- [ihash](https://crates.io/crates/ihash)
