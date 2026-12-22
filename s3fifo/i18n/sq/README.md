# s3fifo

Kashë S3-FIFO me një tërthilje, e imune ndaj ndotjes nga skanimi, me tarifim sipas peshës në bajte.

Bazuar në strukturën me tri radhë të S3-FIFO (radha small përthith skanimet njëherëshe me renditje, radha main ruan elementet e nxehta me frekuencë të lartë, radha ghost regjistron përmbledhjet e elementeve të zhvendosura nga small për të realizuar ngritjen e drejtpërdrejtë në rikthim), gjatë shkrimit dhe zhvendosjes ruhet rreptësisht që përdorimi total i bajteve të mos e kalojë kufirin. Brenda përdoret indeksim i vetëm me hash, radhë dyanshme intruzive dhe ripërdorim i vendeve, duke shmangur klonimin e çelësve dhe llogaritjen e përsëritur të hash-it në rrugët e elementeve të nxehta.

## Shembull përdorimi

```rust
use s3fifo::S3Fifo;

fn main() {
  // Krijoni një kashë me kufi maksimal prej 1000 bajte (radha small rreth 100 bajte, radha main rreth 900 bajte).
  let mut cache = S3Fifo::new(1000);

  // Shkruani elemente të nxehta dhe rritni frekuencën e qasjes përmes get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek vetëm lexon vlerën dhe nuk e rrit frekuencën e qasjes.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Një skanim me renditje e mbush radhën small dhe nuk zhvendos elementet e nxehta nga main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Ulja e buxhetit gjatë ekzekutimit; pjesa e tepruar zhvendoset menjëherë sipas politikës.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Hiqni aktivisht elementet dhe zbrazni kashën.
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

## Shpjegim i ndërfaqes

- `S3Fifo::new`: krijon një instancë kashë me buxhet maksimal të caktuar në bajte (kufiri i poshtëm është 1 bajt).
- `max_byte` dhe `used_byte`: kërkojnë kufirin aktual të buxhetit dhe numrin e bajteve të zëna.
- `len` dhe `is_empty`: kërkojnë numrin e elementeve aktuale dhe gjendjen e zbrazësisë.
- `set_max_byte`: rregullon dinamikisht buxhetin e bajteve dhe zhvendos menjëherë elementet që e tejkalojnë atë.
- `get` dhe `peek`: lexojnë vlerën e kashës; `get` e rrit numërimin e frekuencës, ndërsa `peek` nuk ndryshon gjendjen e zhvendosjes.
- `insert`: shkruan ose zëvendëson elementin sipas `weight_byte` të shpeshtuar; kur një element i tepron kufirin, fshin çelësin e vjetër dhe kthen `false`.
- `remove` dhe `clear`: heqin çelësin e caktuar dhe çlirojnë numërimin e bajteve, ose zbrazin të gjithë elementet dhe regjistrat e ghost.

## Varësi

- [ihash](https://crates.io/crates/ihash)
