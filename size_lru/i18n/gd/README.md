# size_lru

Cache variable-length objects on a byte budget. LHD, based on recent access intervals and historical hit patterns, preferentially evicts entries with lower expected hits per byte.

Object storage can use it to cache metadata or hot shards. The cache key should include object version and shard position to avoid reading stale content after an overwrite.

## Usage

Faic an còd slàn a dh'fhaodar a ruith aig [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // The value about to be removed can be read before eviction
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Evicting key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // Write another entry to trigger eviction
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Size parameter

The `size` in `set` represents the bytes occupied by the value itself. The cache automatically adds a fixed `ENTRY_OVERHEAD` (96 bytes) per record to the budget.

A single record that exceeds the budget including overhead will not be written. If the key already exists, the old entry is removed and the callback is triggered.

The budget only constrains the total entry accounting. Container reserved space, statistics tables, and undeclared heap allocations affect actual memory usage. When caching large objects, charge per shard to avoid truncating lengths that exceed the `u32` range.

## Eviction callback

`OnRm` is triggered before removal or eviction; the value about to be removed can be read via `cache.peek(key)`. The callback only receives a read-only cache reference and cannot modify cache state. Overwrites that fit within the budget do not trigger the callback.

When no callback is needed, use `Lhd::new(max)`; the default callback `NoOnRm` produces no extra action.

## Interface

- `Lhd::new(max)`: Create a cache with the specified byte budget.
- `Lhd::with_on_rm(max, on_rm)`: Create a cache with a removal callback.
- `get(&mut self, key)`: Read the value and update hit statistics.
- `peek(&self, key)`: Read the value without updating hit statistics.
- `set(&mut self, key, val, size)`: Write or update an entry; evict when the budget is exceeded.
- `rm(&mut self, key)`: Remove by key.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: View or dynamically adjust the byte budget (when shrinking, immediately evict per LHD and trigger `OnRm`
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: sampladh cuimhne an-asgaidh thar phlataform (Linux: cgroup v2 a' toirt air dòigh le `/proc/meminfo`; macOS: a' leughadh `host_statistics64`) is smachdaire gèillteach air comas le claonadh crìochan àrd is ìosal, sgaoileadh co-ionann nan sliseanan, is seasmhachadh hysteresis.
- `SizeLru`: eadar-aghaidh còrachaidh coitcheann, air a bheil `Lhd` is `NoCache` air an cur an gnìomh.
- `NoCache`: còrachadh gun ghnìomh, faodaidh e còrachadh a dhìon ann an còd farsaingeach no a bhith mar bhonn-lìn.
- `ENTRY_OVERHEAD`: cunbhalach caitheamh stèidhichte gach clàrach.

## Dealbhaidh

- Sgaradh eadar meata-dhàta teth is luchd fuar. Nuair a thathar a' sgioblachadh tro shampladh, chan eil ach an t-àireamh de mheata-dhàta (16 bheàrtean gach clàrach) air a sganadh, a lughdaicheas caillteanan loidhnichean an còrachaidh.
- Tha an neach-innse a' paca aiseamh 32-bit is slat 32-bit a-steach aon `u64`; chan eil eanchaid anns an luchd a-mhàin, gus duplataidh clòin a sheachnadh. Sgrùdadh sreachteachd le sguabadh air ais, gun chruinneachadh clach-uamhainn.
- Tha an luchd a' cumail luach aiseamh an eanchaid; chan fheum aiseamh ùr a ràdh nuair a thathar a' toirt a-mach no a' gluasad aonadan aig an deireadh.
- Tha an t-ùine fuar a' roinn taighe-dàta dùmhlachd aon-leughaidh. Tha gach roinn aois a' dèanamh àireamhan buaidh, sgioblachaidh, is dùmhlachd air an toirt a-steach. Chan eil an lughdachadh cearcallach a' làimhseachadh ach roinnean air an cur an sàs.
- Tha còrachaidh beaga a' dol tro na tagraichean; tha còrachaidh mòra a' sampladh air thuaiream, a' dèanamh coimeas air astar 256 clàrach. Stad nuair a chithear dùmhlachd nialasach. Nuair a thathar a' leudachadh clàrach ann am bà, thuit e a-mach dhen chuid taghte an toiseach, gus sgioblachadh sa bhad a sheachnadh.

## Dùmhlachd

Nuair a tha sgaradh aiseamh cothromach agus fad an eanchaid stèidhichte, 's e O(1) an ùine dùil airson lorg is sguabadh. Tha sgrìobhadh aonair a' toirt a-mach e clàrachan le ùine dhùmhlachd O(1 + e). Feumaidh eanchaith fhada a bhith a' gabhail a-steach cosg aiseamh is coimeas; bhuaidheas gairmean-cuairt, fuasgairean, is ùrachaidh staitistigeach cearcallach an dàile gach obair.

Gabhaidh na h-àireamhan sreichte is an neach-innse àite a rèir ìre àirde eachdraidh nan clàrachan; chan eil an cumas air a chall às deidh sguabadh. Gabhaidh gach àireamh staitistigeach 16 KiB; le uile air an cur an sàs, 's e 672 KiB a th' ann gach innse.

Tha e an urra ri [fastrand](https://crates.io/crates/fastrand) airson sampladh, is [ihash](https://crates.io/crates/ihash) airson aiseamh a dh'obrachadh a-mach.

## Cùl-fhiosrachadh

Ann an 1966, dhearbh László Bélády poileasaidh sgioblachaidh as fheàrr MIN/OPT: sgaoil an clàrach as fhaide air adhart a gheibh cothrom air. Feumaidh a' phoileasaidh seo fios mu dh'fhaighnealan san àm ri teachd, chan urrainnte a cur an gnìomh gu dìreach.

Ann an 2018, dh'fhoillsich Nathan Beckmann is com-pàirtichean [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) aig NSDI, a' modalachadh sgioblachadh còrachaidh mar cheist optamachaidh airson an àireamh de bhuaidhean a mheasgachadh fo chumantas stèidhichte, a' cleachdadh ùine roimhe gus an àireamh dùil de bhuaidhean a thuairme, an uairsin a' roinn le meud a' chlàraich gus dùmhlachd buaidh fhaighinn, leis sin taghadh an t-siubhalaiche.
