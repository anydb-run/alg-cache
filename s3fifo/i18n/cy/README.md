# s3fifo

Cache cof un-thread S3-FIFO sy'n gwrthsefyll llygredd sganio ac sy'n codi tâl yn ôl pwysau beit.

Yn seiliedig ar strwythur tri chwŷ S3-FIFO (mae'r cwŷ `small` yn amsugno sganio trefnol untro, mae'r cwŷ `main` yn cadw cofnodion pwynt poeth aml-ddefnydd, ac mae'r cwŷ `ghost` yn cofnodi crynodebau a ddifeddwyd o `small` er mwyn galluogi dyrchafiad uniongyrchol ar ail-ymweliad), mae'n cynnal yn llym nad yw cyfanswm y defnydd beit dros y terfyn wrth ysgrifennu a difethu. Yn fewnol, defnyddir mynegai hash untro, ciw ddwyochrog ymwthiol ac ailddefnyddio slotiau, gan osgoi clonio allweddi ac ailgyfrifo hash ar y llwybrau poeth.

## Enghraifft o ddefnydd

```rust
use s3fifo::S3Fifo;

fn main() {
  // Creu cache â therfyn uchaf o 1000 beit (tua 100 beit ar gyfer y cwŷ small, tua 900 beit ar gyfer y cwŷ main).
  let mut cache = S3Fifo::new(1000);

  // Ysgrifennu cofnodion poeth a chynyddu amlder mynediad drwy get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // Nid yw peek yn darllen ond y gwerth, ac ni fydd yn cynyddu amlder mynediad.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Mae un sganio trefnol yn llenwi'r cwŷ small, ac ni fydd yn difethu cofnodion poeth yn main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Lleihau'r gyllideb wrth redeg; caiff y gwarged ei ddifethu ar unwaith yn ôl y polisi.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Dileu cofnodion yn weithredol a gwagio'r cache.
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

## Disgrifiad o'r rhyngwyneb

- `S3Fifo::new`: Creu enghraifft cache â chyllideb beit fwyaf penodol (y lleiafswm yw 1 beit).
- `max_byte` a `used_byte`: Holi'r terfyn cyllideb presennol a nifer y beitiau a ddefnyddiwyd.
- `len` a `is_empty`: Holi nifer y cofnodion byw presennol a'r cyflwr gwag.
- `set_max_byte`: Addasu'r gyllideb beit yn ddeinamig a difethu'r cofnodion sy'n fwy na'r terfyn ar unwaith.
- `get` a `peek`: Darllen gwerthoedd y cache; mae `get` yn cynyddu'r cyfrif amlder, nid yw `peek` yn newid y cyflwr difethu.
- `insert`: Ysgrifennu neu drosysgrifennu cofnod yn ôl `weight_byte` penodol; pan fo un cofnod dros y terfyn, dileu'r hen allwedd a dychwelyd `false`.
- `remove` a `clear`: Tynnu allwedd benodol a rhyddhau'r cyfrif beit, neu wagio'r holl gofnodion a chofnodion ghost.

## Dibyniaethau

- [ihash](https://crates.io/crates/ihash)
