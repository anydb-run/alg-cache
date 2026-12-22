# s3fifo

Cuimhne aon-shnàithleach S3-FIFO a tha dìonach an aghaidh truailleadh sganadh agus a’ cosg a rèir cuideam bhaitis.

Stèidhichte air structar trì-sreath S3-FIFO (sreath small a mheudaicheas sganadh sreathach aon-ùine, sreath main a chumas a-steach nithean teth le tricead àrd, agus sreath ghost a chlàras geàrr-chunntasan nithean a chaidh a chur às a’ small gus àrdachadh dìreach a cheadachadh air ath-ghabhail), cumaidh e gu teann gu bheil an cur-ris iomlan nam baitis fo uachdar-màksa rè sgrìobhaidh agus cur às. Air an taobh a-staigh, bidh e a’ cleachdadh clàr-amais aon-hash, sreath dà-thaobhach ionnsaigheach, agus ath-chleachdadh sliotain, gus clonadh iuchraichean agus àireamhachadh hashachaidh dùbailte air slighean teth a sheachnadh.

## Eisimpleir cleachdaidh

```rust
use s3fifo::S3Fifo;

fn main() {
  // Cruthaich cache le uachdar-màksa de 1000 bait (sreath mu 100 bait airson small, sreath mu 900 bait airson main).
  let mut cache = S3Fifo::new(1000);

  // Sgrìobh a-steach nithean teth agus àrdaich an tricead ruigsinn tro get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // Chan eil peek ach a’ leughadh an luach; cha chuireas e ris an tricead ruigsinn.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Nuair a lìonar an sreath small le sganadh sreathach aon-ùine, cha tèid nithean teth ann am main a chur às.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Lùghdaich an buidseit rè ruith; thèid an cuid a bharrachd a chur às sa bhad a rèir a’ phoileasaidh.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Sguab às nì gu gnìomhach agus glan am cache.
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

## Mìneachadh air na h-eadar-aghaidhean

- `S3Fifo::new`: Cruthaich eisimpleir cache le buidseat bhaitis as àirde air a shònrachadh (ìre as ìsle: 1 bait).
- `max_byte` agus `used_byte`: Faigh uachdar a’ bhuidseit an-dràsta agus an àireamh de bhait a chaidh a chleachdadh.
- `len` agus `is_empty`: Faigh àireamh nan nì beò an-dràsta agus an eil e falamh.
- `set_max_byte`: Atharraich buidseat nam baitis gu dinimigeach agus cuir às sa bhad do na nì a bhios a’ dol thairis.
- `get` agus `peek`: Leugh luachan a’ cache; meudaichidh `get` an cunnt tricead, ach cha atharraich `peek` staid a’ chur às.
- `insert`: Sgrìobh no sguab thairis nì a rèir `weight_byte` soilleir; ma dh’fhasas aon nì thairis air an uachdar, sguab às an iuchair shean agus tille `false`.
- `remove` agus `clear`: Thoir às iuchair shònraichte agus saor an cunnt bhaitis, no glan a h-uile nì agus clàran ghost.

## Eisimeileachdan

- [ihash](https://crates.io/crates/ihash)
