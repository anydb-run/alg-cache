# heavy_keeper

Rhadjraiddolol allweddau poel mewn atgof gorweddol ar gyfer amgylcheddau `no_std`, sy'n gweithredu algorithmaid dirwediad esbonyddol HeavyKeeper.

Cynhesa bintiau a chyfrifon mewn tabl SoA o faint sefydlog, gyda phont leiaf ynghamau i gynnal Top-K; dim rhagleniad pont wrth oroli allweddau oer.

Cefnoga cyflymiad dirwediad grŵp a amcangyfrif grŵp drwy [fearless_simd](https://crates.io/crates/fearless_simd), gyda chyfrifiadau hash yn defnyddio [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Nodweddion

- Cymhlethdod atgof sefydlog: mae'r tabl bintiau yn gorwedd `fp_li` a `count_li` ar wahân; penodir cynhwysiad y tabl a slotiau Top-K ar amser crëad
- Dirwediad esbonyddol: cyfrifir tebygolrwydd dirwediad drwy edrychlwythiad sefydlog-pwynt yn y cyfnod cyfansoddi; ffynhonnell ffwndodol `xorshift64*` fewnol; dim gweithrediadau rhifiannol ar y rhedfaen
- Dim rhagleniad ar gyfer allweddau oer: ni chaiff eiconau bythau'r allwedd eu rhaglenio ond pan mae allwedd yn mynd i mewn i'r bont leiaf ynghamau neu'n ei amnewyd
- Trawniadu symudol: gweithredir dirwediad hanner-oes grŵp a amcangyfrif amlder grŵp drwy `fearless_simd`; pan fo `std` wedi'i ddiffoddio, dychweleddir yn awtomatig i weithredu sefydlog
- Dim cod ansaf: ysgrifennwyd mewn Rust yn llwyr ddiogel; clampsir paramwrau ymestyniad yn awtomatig; nid yw'n gorgyffwrdd unrhyw banychu

## Dangos defnydd

```rust
use heavy_keeper::HeavyKeeper;

fn main() {
  let mut tracker = HeavyKeeper::with_k(3);

  for _ in 0..50 {
    tracker.record(b"hot:home");
  }
  for _ in 0..30 {
    tracker.record(b"hot:search");
  }
  for _ in 0..15 {
    tracker.record(b"hot:profile");
  }
  for i in 0..200u32 {
    let key = format!("cold:{i}");
    tracker.record(key.as_bytes());
  }

  // Dargoddefn cynhwysiad y tabl sefydlog, trothwy'r bont a gwerth amcangyfrif allwedd unigol
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Amcangyfrif yn grwpiau hashiau cynbodedig
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Dargoddefn allweddau poel mewn drefn dargynyddol fesul gwerth cyfrif
  println!("top_li        : {:?}", tracker.top_li());

  // Gweithredu hanner oes gyfan a glirio ar gyfer ail ddefnydd
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Manylebau'r rhyngwyneb

- `HeavyKeeper::new(k, width, depth)`：crëir olryddwr gyda therfyn Top-K, lled bint a nifer rhewau penodol; clampsir lled a nifer rhewau yn awtomatig, clampsir lled i bŵer o ddau i fyny
- `HeavyKeeper::with_k(k)`：crëir olryddwr gyda chyfansoddiad L1 gorweddol wrth gwlyd
- `record(key)`：cyfrifir hash a chofnodir ymddangos allwedd, dargoddefn amcangyfrif amlder presennol
- `record_with_hash(hash, key)`：cofnodir ymddangos allwedd gyda hash cynbodedig, ond defnyddir y bont leiaf ynghamau os yw'n bosib bod allwedd yn mynd i mewn i Top-K
- `record_hash(hash)`：diweddiadau'n unig cyfrifau'r tabl bintiau, heb gyffwrdd â bont Top-K
- `estimate(key)`：dargoddefn amcangyfrif amlder presennol allwedd
- `estimate_hash(hash)`：dargoddefn amcangyfrif amlder yn ôl hash cynbodedig
- `estimate_batch(hash_li, out)`：amcangyfrif trawniedig amlder hashiau ym mhennod cyffredinol
- `decay_all()`：drwy ddefnyddio `fearless_simd`, symudir cyfrifau'r bintiau a chyfrifau Top-K i'r dde ac yn haneru, ac atgyrchir eiconau sydd wedi cyrraedd sero
- `decay_all_scalar()`：hanner oes gyfan mewn gweithredu sefydlog, ar gyfer dilysu cymharol
- `top_li()`：dargoddefn gweinydd allweddau poel wedi'u trefnu mewn drefn dargynyddol fesul amcangyfrif amlder a chyfrifau
- `min_top_count()`：dargoddefn cyfrif leiaf y bont leiaf ynghamau; os nad yw'r bont yn llawn neu'r terfyn yn sero, dargoddefn sero
- `clear()`：gliri'r tabl bintiau, Top-K a sefyllfa'r ffynhonnell ffwndodol
- `memory_bytes()`：dargoddefn cynhwysiad bythau sefydlog y tabl bintiau a slotiau Top-K, heb gynnwys eiconau hyblyg allweddau poel a chadwyd
