# heavy_keeper

Konstantmemoria varmpunkta-ŝlosila spurilo por `no_std`-medio, kiu efektivigas la eksponentan malrapidiĝan algoritmon de HeavyKeeper.

Ĝi konservas fingrospurojn kaj nombrojn en fiksgranda SoA-bukeda tabulo kaj uzas limigitan minimuman stakon por prizorgi Top-K; skribado de malvarmaj ŝlosiloj postulas nulan stakan asignon.

Ĝi subtenas akcelon de amasa malrapidiĝo kaj amasa taksado per [fearless_simd](https://crates.io/crates/fearless_simd), kaj la haŝkalkulo uzas [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Trajtoj

- Fiksa memora okupo: la bukeda tabulo konservas `fp_li` kaj `count_li` aparte; la tabulkapablo kaj la Top-K-spacoj estas determinitaj dum kreado
- Eksponenta malrapidiĝo: la malrapidiĝa probableco estas kalkulata per kompiltempa fikspunkta tabulseko; enkonstruita determinisma pseŭdohazarda fonto `xorshift64*`; neniu floskoma operacio dum funkciado
- Nula asigno por malvarmaj ŝlosiloj: kopio de ŝlosilaj bajtoj estas asignata nur kiam la ŝlosilo eniras aŭ anstataŭigas elementon en la limigita minimuma stako
- Portebla vektorigo: per `fearless_simd` ĝi plenumas amasan duonvivan malrapidiĝon kaj amasan frekvencan taksadon; kiam `std` estas malŝaltita, ĝi aŭtomate revenas al la skalaria efektivigo
- Neniu nesekura kodo: skribita tute per sekura Rust; parametroj ĉe eksterordinaraj limoj estas aŭtomate limigitaj; paniko ne estas kaŭzata

## Ekzemplo de uzo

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

  // Elmontri la fiksan tabulkapablon, la stakan limon kaj la taksitan valoron por unu ŝlosilo
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Amase taksar aron de antaŭkalkulitaj haŝoj
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Elmontri varmpunktajn ŝlosilojn laŭ malkreskanta nombro
  println!("top_li        : {:?}", tracker.top_li());

  // Plenumi tutan duonvivan malrapidiĝon kaj malplenigi por reuzo
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Interfaca priskribo

- `HeavyKeeper::new(k, width, depth)`: kreas spurilon kun donita supra limo por Top-K, bukeda larĝo kaj vicoj; larĝo kaj vicoj estas aŭtomate limigitaj, kaj larĝo estas rondigita supren al potenco de du
- `HeavyKeeper::with_k(k)`: kreas spurilon per la defaŭlta L1-loĝiga agordo
- `record(key)`: kalkulas la haŝon kaj registras unu aperon de la ŝlosilo; redonas la aktualan taksitan frekvencon
- `record_with_hash(hash, key)`: registras aperon de la ŝlosilo per antaŭkalkulita haŝo; aliras la minimuman stakon nur kiam la ŝlosilo eble eniros Top-K
- `record_hash(hash)`: ĝisdatigas nur la bukedajn nombrojn, ne tuŝas la Top-K-stakon
- `estimate(key)`: redonas la aktualan taksitan frekvencon de la ŝlosilo
- `estimate_hash(hash)`: redonas la taksitan frekvencon laŭ antaŭkalkulita haŝo
- `estimate_batch(hash_li, out)`: vektorigas amasan taksadon de haŝfrekvencoj en la intervalo de komuna antaŭsufikso
- `decay_all()`: per `fearless_simd` ĝi duonigas ĉiujn bukedajn kaj Top-K-nombrojn per dekstra bitŝovo kaj forigas la nulletigitajn elementojn
- `decay_all_scalar()`: skalaria referenca efektivigo de la tuta duonviva malrapidiĝo, uzata por kompara kontrolo
- `top_li()`: redonas tranĉaĵon de varmpunktaj ŝlosiloj kaj iliaj nombroj, ordigitaj laŭ malkreskanta taksita frekvenco
- `min_top_count()`: redonas la minimuman nombron de la plena minimuma stako; se la stako ne estas plena aŭ la supra limo estas nulo, ĝi redonas nulon
- `clear()`: malplenigas la bukedan tabulon, Top-K kaj la staton de la hazarda fonto
- `memory_bytes()`: redonas la fiksan bajtan kapaciton de la bukedaj tabuloj kaj Top-K-spacoj, sen inkluzivi la variabllongajn bajtojn de konservitaj varmpunktaj ŝlosiloj
