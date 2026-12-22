# s3fifo

Stóras cuimhne aon-snáith S3-FIFO frith-thineáil-scaoibhe, a dhéanann íoc as de réir mheáchain bail.

Bunaithe ar struchtúr trí chadain S3-FIFO (glacann an chadán small scannáil sheicheamhacha aon-uaire isteach, coinníonn an chadán main na míreanna teo ard-mhiníochta, agus taifeadaíonn an chadán ghost achoimre ar na míreanna a chuirtear amach ó small chun ardú díreach a chumasú ar rochtan arís), coinnítear go docht an t-úsáid iomlán bait gan teorainn a shárú le linn scríbe agus aisíobairt. Úsáidtear go hinmheánach innéacsú hash aon-uaire, cainníocht dhá-threallach ionsáiteach agus athúsáid sliotán, chun cóipeáil eochair agus ríomh hash iolraithe ar na bealaí teo a sheachaint.

## Sampla Úsáide

```rust
use s3fifo::S3Fifo;

fn main() {
  // Cruthaigh stóras cuimhne le teorainn 1000 bait (thart ar 100 bait don chadán small, thart ar 900 bait don chadán main).
  let mut cache = S3Fifo::new(1000);

  // Scríobh míreanna teo agus méadaigh minicíocht rochtana trí get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // Ní dhéanann peek ach an luach a léamh; ní mhéadaíonn sé minicíocht rochtana.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Líonann scannán seicheamhach aon-uaire an chadán small gan na míreanna teo sa chadán main a chur amach.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Laghdaigh an buiséad le linn feidhmiúcháin; aisíobairtítear an chuid a sháraíonn é láithreach de réir na polasáice.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Scrios míreanna go gníomhach agus foláigh an stóras cuimhne.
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

## Míniú ar an gComhéadan

- `S3Fifo::new`: cruthaíonn sé sampla stóra cuimhne le buiséad uasta bail arna shonrú (íosmhéad 1 bait).
- `max_byte` agus `used_byte`: faigh an teorainn bhuiséid reatha agus líon na mbait atá in úsáid.
- `len` agus `is_empty`: faigh líon na míreanna beo reatha agus an staid folamh.
- `set_max_byte`: athraigh an buiséad bait go dinimiciúil agus aisíobairtíodh na míreanna a sháraíonn é láithreach.
- `get` agus `peek`: léigh luach an stóra cuimhne; méadaíonn `get` an comhaireamh minicíochta, ach ní athraíonn `peek` an staid aisíobairt.
- `insert`: scríobh nó in-úsáid mír de réir `weight_byte` foilseach; má sháraíonn mír aonair an teorainn, scriostar an eochair shean agus tabharfar `false` ar ais.
- `remove` agus `clear`: bain eochair arna sonrú agus saor an comhaireamh bait, nó foláigh gach mír agus gach taifid ghost.

## Spleáchais

- [ihash](https://crates.io/crates/ihash)
