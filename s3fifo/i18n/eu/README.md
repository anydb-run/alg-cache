# s3fifo

Byte-pisuko tarifazketa duen eskanatze-kutsaduraren aurkako S3-FIFO kate bakarreko memoria-zaharberritzea.

S3-FIFO hiru ilarako egituran oinarrituta (small ilarak behin bakarreko eskanatze sekuentzialak xurgatzen ditu, main ilarak sarritan erabiltzen diren elementu hotak gordetzen ditu, eta ghost ilarak small iletik kanporatutako laburpenak erregistratzen ditu berriz sartzean zuzenean sustatzeko), idaztean eta kanporatzean zorrotz mantentzen da byte-erabilera osoa muga gainditu gabe. Barruan hash-indize bakarra, bi noranzkoko ilara intrusiboa eta sloten berrerabilera erabiltzen dira, elementu hoten bideetan giltzen klonazioa eta hash-kalkulu bikoiztuak saihesteko.

## Erabilera-adibidea

```rust
use s3fifo::S3Fifo;

fn main() {
  // Sortu 1000 byteko gehieneko muga duen zaharberritzea (small ilarak gutxi gorabehera 100 byte, main ilarak gutxi gorabehera 900 byte).
  let mut cache = S3Fifo::new(1000);

  // Idatzi elementu hotak eta handitu sarbide-maiztasuna get bidez.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek-ek balioa bakarrik irakurtzen du eta ez du sarbide-maiztasuna handitzen.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Eskanatze sekuentzial bakar batek small ilara betetzen du, main ilarako elementu hotak kanporatu gabe.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Exekuzioan bajetua txikitzen da; muga gainditzen duten elementuak berehala kanporatzen dira politikaren arabera.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Ezabatu elementuak eskuz eta hustu zaharberritzea.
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

## Interfazearen azalpena

- `S3Fifo::new`: zehaztutako gehieneko byte-bajetua duen zaharberritze-instantzia sortzen du (gutxieneko muga 1 byte da).
- `max_byte` eta `used_byte`: uneko bajetu-muga eta erabilitako byte kopurua kontsultatzen dituzte.
- `len` eta `is_empty`: uneko elementu bizi kopurua eta hutsik dagoen egoera kontsultatzen dituzte.
- `set_max_byte`: byte-bajetua dinamikoki doitzen du eta muga gainditzen duten elementuak berehala kanporatzen ditu.
- `get` eta `peek`: zaharberritze-balioa irakurtzen dute; `get`-ek maiztasun-kontagailua handitzen du, `peek`-ek ez du kanporatze-egoera aldatzen.
- `insert`: `weight_byte` esplizituaren arabera idatzi edo gainidazten du elementua; elementu bakar batek muga gainditzen badu, giltza zaharra ezabatu eta `false` itzultzen du.
- `remove` eta `clear`: zehaztutako giltza kentzen du eta byte-kontagailua askatzen du, edo elementu guztiak eta ghost erregistroak husten ditu.

## Mendekotasunak

- [ihash](https://crates.io/crates/ihash)
