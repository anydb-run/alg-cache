# tinylfu

TinyLFU frequency admission filter na may konstanteng memorya, nakabatay sa Count-Min Sketch, gatekeeper Bloom filter, at peryodikong halving decay; sa napakababang gastos ng memorya, pinipigil ang single-scan traffic at pinapataas ang cache hit rate.

Sumusuporta sa pagpapatakbo sa no-std environment; ang halving decay at paglilinis ay binibilis ng vector instructions ng [fearless_simd](https://crates.io/crates/fearless_simd), ang raw key hash ay binibigyan ng [ihash](https://crates.io/crates/ihash), at walang unsafe code sa buong proseso.

${ ./bench.md }

## Demo ng Paggamit

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inisyalisa ang filter ayon sa tinatayang 1024 active items.
  let mut filter = TinyLfu::new(1024);

  // I-record ang hot key sa maraming pagkakataon at i-record ang cold key sa isang pagkakataon.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Tanungin ang frequency estimate ng isang item.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Aminin lamang kapag ang candidate frequency ay mahigpit na mas mataas kaysa sa na-evict na item.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // I-record ng batch at i-query ng batch ang pre-hashed keys.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Gamitin ang vector instructions upang i-halving ang sketch at i-clear ang gatekeeper filter.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Pahayag ng Interface

- `TinyLfu::new`: Awtomatikong tinutukoy ang sketch width, gatekeeper bit width, at halving threshold ayon sa inaasahang laki ng hot keys.
- `TinyLfu::with_params`: Malinaw na tinutukoy ang sketch width, gatekeeper bit width, at decay threshold; awtomatikong nare-round up sa power of two at ligtas na tinutugon ang zero o napakaliit na parameter; kapang zero ang gatekeeper bit width, i-skip ang gatekeeper filtering, at kapang zero ang threshold, i-disable ang auto halving.
- `record_hash`, `record_key`: I-record ang isang access at i-return ang saturated na kasalukuyang frequency estimate.
- `record_batch`: I-record ng batch ang pre-hashed keys; sa mga range na hindi naka-trigger ang decay window, gumagamit ng interleaved fast path.
- `estimate_hash`, `estimate_key`: Tanungin ang kasalukuyang frequency estimate ng isang item.
- `estimate_batch`: Sa interleaved na paraan, i-batch ang query ng frequency estimate ng overlapping prefix ng dalawang slice.
- `admit_hash`, `admit_key`: I-return ang true kapag ang candidate frequency ay mahigpit na mas mataas kaysa sa evicted item.
- `reset`: Gamitin ang vector instructions upang nang pantay-pantay i-halving ang mga sketch counter, i-zero ang gatekeeper filter, at i-halving ang sample count.
- `clear`: I-zero ang sketch, gatekeeper filter, at sample count.
- `memory_bytes`: I-return ang heap memory bytes na ginagamit ng sketch at gatekeeper buffer.

## Mga Pangunahing Disenyo

- Gumagamit ang frequency counting ng 4-bit saturated counter, na may fixed na limit na labing-lima, upang maiwasan ang matagal na monopolyo ng mga hot key at mapanatili ang napakaliit na memory footprint.
- Sa bawat 8-byte block, naka-pack ang apat na linya ng counter, at ang isang query at update ay nasa iisang cache line, habang pinapakita ang kontinyu na byte array sa labas upang suportahan ang vector halving.
- Pinipigil ng gatekeeper filter ang mga key na unang lumingon, upang maiwasang pinalutin ng one-time scan data ang main sketch, at kapag nagsisimulang halving, saboy na i-zero.
- Sa default, na-enable ang `std` feature upang matukoy nang dinamiko ang vector instruction set; kapag na-disable ang default features, bumabalik sa pure safe scalar path at ganap na compatible sa no-std environment.
