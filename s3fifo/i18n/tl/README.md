# s3fifo

Isang S3-FIFO single-threaded memory cache na anti-scan-pollution at may pagsulat batay sa bigat ng byte.

Batay sa S3-FIFO three-queue structure (ang small queue ay tumatanggap ng one-time sequential scans, ang main queue ay nagbabantay ng mga high-frequency hot entries, at ang ghost queue ay nagtatala ng mga summary ng mga inalis mula sa small queue upang ma-realize ang direct promotion sa re-access), mahigpit na pinapanatili ang kabuuang paggamit ng byte na hindi lampaag ang limitasyon sa pagsulat at pag-aalis. Sa loob, gumagamit ito ng single hash index, intrusive doubly-linked queue, at slot reuse upang maiwasan ang key cloning at paulit-ulit na hash computation sa mga hot path.

## Halimbawa ng Paggamit

```rust
use s3fifo::S3Fifo;

fn main() {
  // Gumawa ng cache na may 1000-byte na upper limit (humigit-kumulang 100 bytes para sa small queue, 900 bytes para sa main queue).
  let mut cache = S3Fifo::new(1000);

  // Isulat ang mga hot entry at pataasin ang access frequency gamit ang get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // Ang peek ay bumabasa lamang ng value at hindi nito pinapataas ang access frequency.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Ang isang sequential scan ay pupupuno sa small queue nang hindi inaalis ang mga hot entry sa main queue.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Paggawa ng budget reduction habang tumatakbo; agad na aalisin ang mga lumalampas ayon sa patakaran.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Aktibong burahin ang mga entry at linisin ang cache.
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

## Paliwanag sa Interface

- `S3Fifo::new`: Gumagawa ng cache instance na may tinukoy na maximum byte budget (ang lower bound ay 1 byte).
- `max_byte` at `used_byte`: Kinukuha ang kasalukuyang budget limit at ang bilang ng mga naka-occupy na byte.
- `len` at `is_empty`: Kinukuha ang kasalukuyang bilang ng mga nabubuhay na entry at ang empty status.
- `set_max_byte`: Dinamikong inaayos ang byte budget at agad inaalis ang mga lumalampas na entry.
- `get` at `peek`: Binabasa ang cache value; pinapataas ng `get` ang frequency count, habang hindi binabago ng `peek` ang eviction status.
- `insert`: Nagsusulat o nag-o-overwrite ng entry gamit ang eksplisitong `weight_byte`; kung lumampas ang isang entry sa limitasyon, buburahin ang lumang key at magbabalik ng `false`.
- `remove` at `clear`: Inaalis ang tinukoy na key at pinapa-release ang byte count, o nililinis ang lahat ng entry at ghost record.

## Mga Dependency

- [ihash](https://crates.io/crates/ihash)
