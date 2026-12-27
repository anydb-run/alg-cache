# heavy_keeper

Rianaitheoir cliceáilte teo i gcuimhne sheasta do thimpeallachtaí `no_std`, a chuireann algartam meath easpónantúil HeavyKeeper chun feidhme.

Stórálaítear méarloirigh agus cuntais i dtábla buicéad SoA de mhéid seasta; coinnítear Top-K le bunbhuaic teoranta, agus scríobhtar cliceáilte fuara le caitheamh nialasach bunbhuaice.

Tacaíonn sé le luasghéarú ar mheath buaiceanna agus ar mheastacháin mhinicíochta buaiceanna trí [fearless_simd](https://crates.io/crates/fearless_simd), agus úsáidtear [ihash](https://crates.io/crates/ihash) chun hashranna a ríomh.

${ ./bench.md }

## Gnéithe

- Tógáil cuimhne seasta: stórálaítear an tábla buicéad go scartha de réir `fp_li` agus `count_li`, agus deimhnítear toisí an tábla agus sliotáin Top-K ag an am cruthaithe
- Meath easpónantúil: ríomhtar dóchúlachtaí meatha le tábla cuardaigh buanagach ag an am compaillithe; foinse bréagrandamach chinntitheach `xorshift64*` ionsuite; gan ríomh snámhphointe ag an am rite
- Cliceáilte fuara le caitheamh nialasach: ní dhéantar cóip de bhaitéir an chliceáil a chur i gcleachtach ach amháin nuair a théann cliceáil isteach sa bhunbhuaic teoranta nó nuair a chuireann sí in áit eile
- Veictearú iníogair: déanar mheath leathré buaiceanna agus meastacháin mhinicíochta buaiceanna trí `fearless_simd`; nuair atá `std` múchta, aistrítear go cur i bhfeidhm scálach go huathoibríoch
- Gan aon chód neamhshábháilte: scríofa i Rust sábháilte amháin; paraiméadair ag teorainneacha eisceachta á gcuingiú go huathoibríoch; ní spreagtar panac

## Léirithe úsáide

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

  // Aschur toise sheasta an tábla, tairseach an bhunbhuaice agus luach measta gach cliceáil
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Meastachán buaice ar thacar hashranna réamh-ríofa
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Aschur cliceáilte teo de réir cuntais, ón luach is airde go dtí an luach is ísle
  println!("top_li        : {:?}", tracker.top_li());

  // Meath leathré foriomlán agus glanadh chun athúsáid
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Míniú ar an gcomhéadan

- `HeavyKeeper::new(k, width, depth)`: cruthaíonn sé rianaitheoir leis an uasteorainn Top-K, leithead buicéad agus líon na n-eintirí a shonraítear; cuingítear an leithead agus líon na n-eintirí go huathoibríoch, agus déantar an leithead a chruinniú suas chuig cumhacht de 2
- `HeavyKeeper::with_k(k)`: cruthaíonn sé rianaitheoir le socrú réamhshocraithe L1 don chónaí
- `record(key)`: ríomhaíonn sé an hashrann agus taifeadaíonn sé tarluithe amháin den chliceáil; tugann sé ar ais an mhinicíocht mheasta reatha
- `record_with_hash(hash, key)`: úsáideann sé hashrann réamh-ríofa chun tarluithe an chliceáil a thaifeadadh; ní rochtanaíonn sé ar an mbunbhuaic ach amháin má d'fhéadfadh an cliceáil dul isteach i Top-K
- `record_hash(hash)`: nuashonraíonn sé cuntais an tábla buicéad amháin, gan baint a dhéanamh le bunbhuaic Top-K
- `estimate(key)`: tugann sé ar ais minicíocht mheasta reatha an chliceáil
- `estimate_hash(hash)`: tugann sé ar ais an mhinicíocht mheasta bunaithe ar an ashrann réamh-ríofa
- `estimate_batch(hash_li, out)`: déanann sé meastachán veicteara ar mhinicíochtaí hashranna laistigh de réimse réamhréamh choitianta
- `decay_all()`: úsáideann sé `fearless_simd` chun gach cuntas sa bhunbhuaic agus i Top-K a laghdú faoi leath (uilleog deas), agus baintear na heinntrí a n-éirigh nialas díobh
- `decay_all_scalar()`: cur i bhfeidhm tagartha scálach don mheath leathré foriomlán, úsáidte chun comparáid agus fíorú a dhéanamh
- `top_li()`: tugann sé ar ais sleamhnán de chliceáilte teo, ordaithe de réir minicíochta mheasta ón luach is airde go dtí an luach is ísle, mar aon lena gcuntais
- `min_top_count()`: tugann sé ar ais an cuntas is lú i mbunbhuaic atá lán; mura bhfuil sí lán nó má tá an uasteorainn nialasach, tugann sé nialas ar ais
- `clear()`: glanann sé an tábla buicéad, Top-K agus staid na foinse randamacha
- `memory_bytes()`: tugann sé ar ais toise bhaitéir sheasta an tábla buicéad agus na sliotáin Top-K, gan na baitéir fhaid-athraitheacha a bhaineann le cliceáilte teo a choinníodh san áireamh
