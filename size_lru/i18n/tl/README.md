# size_lru

Ginag-cache ang mga variable-length na object gamit ang byte budget. Batay ang LHD sa mga pinakamalapit na access interval at sa historical hit pattern, at piniprioridadang i-evict ang mga entry na may mas mababang expected hits bawat byte.

Pwedeng gamitin ng object storage upang i-cache ang metadata o hot shard. Dapat nakalaman ng cache key ang object version at shard position upang maiwasan ang pagbasa ng lumang nilalaman pagkatapos ng overwrite.

## Paggamit

Ang buong executable na code ay nasa [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Maaaring basahin ang halagang aalis bago ang eviction
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Iwalis key={key} val={val}");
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

  // Isang entry pa na isusulat upang mag-trigger ng eviction
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Mga parameter ng laki

Ang `size` ng `set` ay tumutukoy sa bilang ng bytes na tinatayang ng halaga mismo. Awtomatikong idaragdag ng cache ang `ENTRY_OVERHEAD` (96 bytes) na fixed overhead bawat record at isasama sa budget.

Kung ang isang record kasama ang overhead ay lumampas sa budget, hindi isusulat. Kung nakasaexist na ang key, alisin ang lumang entry at i-trigger ang callback.

Pinapalimit lamang ng budget ang kabuuang accounting ng mga entry. Ang reserved space ng container, statistical tables, at mga hindi na-declare na heap allocation ang may epekto sa actual na memory usage. Kapag nag-cache ng malalaking object, maaaring i-charge batay sa shard upang maiwasan ang truncation ng length na lampas sa `u32` range.

## Mga eviction callback

Tinutrigger ang `OnRm` bago ang pag-delete o pag-evict; maaaring basahin ang aalis na halaga gamit ang `cache.peek(key)`. Nakakatanggap lamang ang callback ng read-only na reference sa cache, kaya hindi maibago ang cache state. Ang mga overwrite na na-akomodahin ay hindi nagt-trigger ng callback.

Kung hindi kinakailangan ng callback, gamitin ang `Lhd::new(max)`; ang default na callback `NoOnRm` ay walang karagdagang aksyon.

## Mga interface

- `Lhd::new(max)`: Lumilikha ng cache na may tiyak na byte budget.
- `Lhd::with_on_rm(max, on_rm)`: Lumilikha ng cache na may delete callback.
- `get(&mut self, key)`: Babasahin ang halaga at i-update ang hit statistics.
- `peek(&self, key)`: Babasahin ang halaga, hindi i-update ang hit statistics.
- `set(&mut self, key, val, size)`: Isusulat o i-update ang entry; kung lumampas sa budget, mag-e-evict.
- `rm(&mut self, key)`: Pag-aalisan gamit ang key.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Pagsusuri o dynamic na pag-aayos ng byte budget (sa pagshrink, agad na i-evict batay sa LHD at i-trigger ang `OnRm`), pagtingin sa bilang ng entry at kung baka.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Cross-platform na idle memory sampling (sa Linux ay pinagsasama ang cgroup v2 at `/proc/meminfo`; sa macOS ay binabasa ang `host_statistics64`) at adaptive scaling controller na may upper/lower bound clamping, even shard distribution, at hysteresis debouncing.
- `SizeLru`: Generic na cache interface na naka-implement na sa `Lhd` at `NoCache`.
- `NoCache`: No-op na cache na maaaring gamitin upang patayin ang cache sa generic code o bilang baseline.
- `ENTRY_OVERHEAD`: Konstanteng fixed overhead bawat record.

## Disenyo

- Hiwalay ang hot metadata sa cold payload. Tuwing sampling-based eviction, iscan lamang ang metadata array na 16 bytes bawat entry upang mabawasan ang cache line miss.
- Inia-package ng index ang 32-bit hash at 32-bit slot sa isang `u64`; ang key ay nasa payload lamang upang maiwasan ang repeated cloning. Linear probing kasabay ng back-shifted deletion, walang tombstone accumulation.
- Ang payload ay nagse-store ng hash value ng key; sa eviction at paglipat ng huling entry, hindi na kailangang i-rescan ang object path.
- Ang cold start ay ginagamit ang shared na read-only density table. Bawat age category ay naka-allocate ang hit, eviction, at density arrays ayon sa pangangailangan. Ang periodic decay ay tumutulong lamang sa mga naka-enable na category.
- Maliit na cache: pag-aambag ng mga kandidato; malaking cache: random sampling, hanggang 256 entries ang ma-compare. Kapag nakita ang zero density, maaaring huminto. Kapag pinapalaki ang existing entry, alisin muna ito sa candidate set upang hindi agad ma-evict.

## Complexity

Kapag uniform ang hash distribution at fixed ang key length, ang expected time ng query at delete ay O(1). Isang write na may e entries na ma-evict, ang expected amortized time ay O(1 + e). Ang mahahabang key ay kailangan pa ring i-include ang hash at comparison cost; ang callback, destructor, at periodic statistical updates ay may epekto rin sa single-operation latency.

Ang contiguous array at index usage ay proportional sa historical peak na bilang ng entries; ang kapasidad ay nananatili pagkatapos ng deletion. Bawat statistical array ay 16 KiB; kapag naka-enable ang lahat, 672 KiB ang total bawat instance.

Depende sa [fastrand](https://crates.io/crates/fastrand) para sa sampling at [ihash](https://crates.io/crates/ihash) para sa hash computation.

## Background

Noong 1966, inilantala ni László Bélády ang optimal cache eviction strategy na MIN/OPT: i-evict ang entry na pinakamahuli sa ma-access sa hinaharap. Kailangan nitong malaman ang mga future request, kaya hindi direkta nitong ma-implement.

Noong 2018, si Nathan Beckmann at mga kasama ay nagsulat sa NSDI ng [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), na naging optimization problem ang cache eviction: pag-maximize ng hit count sa ilalim ng fixed memory. Ginamit ang historical access upang i-estimate ang expected hit count, pinagbahagi nito sa entry size upang makakuha ng hit density, at ito ang batayan sa pagpili ng entry na i-evict.
