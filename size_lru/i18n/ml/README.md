# size_lru

ബൈറ്റ് ബഡ്ജറ്റ് അടിസ്ഥാനത്തിൽ വേരിയബിൾ-ലെൻഗ്ത് ഓബ്ജക്റ്റുകൾ കാഷ് ചെയ്യുന്നു. LHD ഏറ്റവും സമീപമുള്ള access interval-ുകളും past hit data-യും അനുസരിച്ച്, ഓരോ ബൈറ്റിനും expected hit count കുറവായ entries-ക്ക് മുൻഗണന നൽകി evict ചെയ്യുന്നു.

Object storage ഇത് ഉപയോഗിച്ച് metadata-യോ hot shards-യോ കാഷ് ചെയ്യാം. Cache key-ൽ object version-ും shard position-ും ഉൾപ്പെടുത്തണം; overwrite write-ന് ശേഷം stale content റീഡ് ചെയ്യുന്നത് ഒഴിവാക്കാൻ.

## ഉപയോഗം

Complete runnable code [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs) കാണുക.

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // evict ചെയ്യുന്നതിന് മുൻപ് നീക്കം ചെയ്യാൻ പോകുന്ന value റീഡ് ചെയ്യാം
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("evict ചെയ്തു key={key} val={val}");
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

  // ഒന്ന് കൂടി write ചെയ്ത് eviction പ്രേരിപ്പിക്കുക
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Size parameters

`set`-ലെ `size` value-ന്റെ സ്വന്തം byte count-നെ സൂചിപ്പിക്കുന്നു. Cache ഓരോ record-നും `ENTRY_OVERHEAD` (96 bytes) fixed overhead ചേർത്ത് budget-ൽ കണക്കാക്കുന്നു.

ഒരു record overhead-സഹിതം budget-ന് മുകളിലെത്തിയാൽ write ചെയ്യുന്നില്ല. ആ key ഇതിനകം നിലവിലുണ്ടെങ്കിൽ, പഴയ entry നീക്കം ചെയ്ത് callback പ്രേരിപ്പിക്കുന്നു.

Budget entries-ന്റെ total accounting-നെ മാത്രം restrict ചെയ്യുന്നു. Container reserved space, stats tables, undeclared heap allocations എന്നിവ actual memory usage-യെ ബാധിക്കും. വലിയ objects കാഷ് ചെയ്യുമ്പോൾ shard-പ്രകാരം charge ചെയ്യാം; `u32` range-നേക്കാൾ കൂടുതലുള്ള lengths truncation ചെയ്യുന്നത് ഒഴിവാക്കാൻ.

## Eviction callback

`OnRm` delete അല്ലെങ്കിൽ evict ചെയ്യുന്നതിന് മുൻപ് trigger ചെയ്യുന്നു; `cache.peek(key)` വഴി നീക്കം ചെയ്യാൻ പോകുന്ന value റീഡ് ചെയ്യാം. Callback-ന് read-only cache reference മാത്രമേ ലഭിക്കൂ; cache state-ൽ മാറ്റം വരുത്താൻ പറ്റില്ല. Budget-ൽ fit ചെയ്യുന്ന overwrite-கள் callback trigger ചെയ്യുന്നില്ല.

Callback വേണ്ടാത്തപ്പോൾ `Lhd::new(max)` ഉപയോഗിക്കുക; default callback `NoOnRm` additional action ഉണ്ടാക്കുന്നില്ല.

## Interface

- `Lhd::new(max)`: നിശ്ചിത byte budget-ഉം cache സൃഷ്ടിക്കുന്നു.
- `Lhd::with_on_rm(max, on_rm)`: delete callback-ഉം cache സൃഷ്ടിക്കുന്നു.
- `get(&mut self, key)`: value റീഡ് ചെയ്ത് hit stats അപ്ഡേറ്റ് ചെയ്യുന്നു.
- `peek(&self, key)`: value റീഡ് ചെയ്യുന്നു; hit stats അപ്ഡേറ്റ് ചെയ്യുന്നില്ല.
- `set(&mut self, key, val, size)`: entry എഴുതുക അല്ലെങ്കിൽ അപ്ഡേറ്റ് ചെയ്യുക; budget-ന് മുകളിൽ പോയപ്പോൾ evict ചെയ്യുന്നു.
- `rm(&mut self, key)`: key പ്രകാരം delete ചെയ്യുന്നു.
- `size(&self)`、`max(&self)`、`set_max(&mut self, max)`、`len(&self)`、`is_empty(&self)`: byte budget കാണുക അല്ലെങ്കിൽ dynamically adjust ചെയ്യുക (shrink ചെയ്യുമ്പോൾ instantly LHD പ്രകാരം evict ചെയ്ത് `OnRm` trigger ചെയ്യുന്നു); entry count-ും empty ആണോ എന്ന്-ും കാണുക.
- `MemProbe`、`SysMemProbe`、`AdaptiveCfg`、`AdaptiveBudget`: cross-platform free memory sampling (Linux: cgroup v2 ഉം `/proc/meminfo`-ും combine ചെയ്ത്, macOS: `host_statistics64` റീഡ് ചെയ്ത്) upper/lower bound clamping, shard-based even distribution, hysteresis debouncing എന്നിവയുള്ള adaptive sizing controller.
- `SizeLru`: general-purpose cache interface; `Lhd`-ഉം `NoCache`-ഉം implement ചെയ്തിട്ടുണ്ട്.
- `NoCache`: no-op cache; generic code-ൽ cache off ചെയ്യാൻ അല്ലെങ്കിൽ baseline ആയി ഉപയോഗിക്കാം.
- `ENTRY_OVERHEAD`: ഓരോ record-നുമുള്ള fixed overhead constant.

## Design

- Hot metadata-യും cold payload-ഉം separate ചെയ്തിരിക്കുന്നു. Sampling-based eviction-ൽ 16 bytes-per-entry metadata array- മാത്രം scan ചെയ്യുന്നു; cache line miss കുറയ്ക്കുന്നു.
- Index 32-bit hash-ും 32-bit slot-ഉം ഒരു `u64`-ൽ pack ചെയ്യുന്നു; key payload-ൽ മാത്രം store ചെയ്യുന്നു, duplicate clone ഒഴിവാക്കാൻ. Linear probing + shift-back deletion; tombstone accumulation ഇല്ല.
- Payload key-യുടെ hash value store ചെയ്യുന്നു; eviction-ഉം last entry move-ഉം ചെയ്യുമ്പോൾ object path re-scan ചെയ്യാൻ ആവശ്യമില്ല.
- Cold start-ൽ shared read-only density table. ഓരോ age class-ും on-demand basis-ൽ hit, eviction, density arrays allocate ചെയ്യുന്നു. Periodic decay enabled class-ുകൾ മാത്രം process ചെയ്യുന്നു.
- ചെറിയ cache-ൽ candidates iterate ചെയ്യുന്നു; വലിയ cache-ൽ random sampling, കൂടാതെ 256 entries വരെ compare ചെയ്യുന്നു. Zero density കണ്ടാൽ നിൽക്കാം. നിലവിലുള്ള entry-യുടെ size വർധിപ്പിക്കുമ്പോൾ ആദ്യം അത് candidate set-ിൽ നിന്ന് remove ചെയ്യുന്നു, instant eviction ഒഴിവാക്കാൻ.

## Complexity

Hash distribution uniform-ഉം key length fixed-ഉം ആണെങ്കിൽ, query-യും delete-യും expected time O(1). ഒരു write e entries evict ചെയ്യുമ്പോൾ, expected amortized time O(1 + e). ദീർഘ key-കൾക്ക് hash-ും comparison-ും cost ചേർക്കണം; callback, destructor, periodic stats update-കളും single-operation latency ബാധിക്കും.

Contiguous arrays-ും index-ും historical peak entry count-ന്റെ proportion-ൽ occupy ചെയ്യുന്നു; delete-ന് ശേഷം capacity നിലനിർത്തുന്നു. ഓരോ stats array 16 KiB; എല്ലാം enabled ആണെങ്കിൽ ഓരോ instance-ൽ total 672 KiB.

[fastrand](https://crates.io/crates/fastrand) sampling-നും, [ihash](https://crates.io/crates/ihash) hash computation-നും dependent.

## Background

1966-ൽ László Bélády optimal cache eviction strategy MIN/OPT അവതരിപ്പിച്ചു: ഭാവിയിൽ ഏറ്റവും late ആക്സസ് ചെയ്യപ്പെടുന്ന entry evict ചെയ്യുക. ഈ strategy future requests മുൻകൂട്ടി അറിയാൻ വേണം; direct-മായി implement ചെയ്യാൻ കഴിയില്ല.

2018-ൽ Nathan Beckmann et al. NSDI-ൽ [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) പ്രസിദ്ധീകരിച്ചു. Cache eviction-നെ fixed memory-ൽ hit count maximize ചെയ്യുന്ന optimization problem ആയി model ചെയ്തു; historical access data ഉപയോഗിച്ച് expected hit count estimate ചെയ്ത് entry size-ലൂടെ divide ചെയ്ത് hit density കണ്ടെത്തുന്നു, അത് അടിസ്ഥാനമാക്കി evict ചെയ്യാൻ target തിരഞ്ഞെടുക്കുന്നു.
