# heavy_keeper

`no_std` inguruneetarako, betiko memoriara lotutako giltza-beroen jarraitzaileria, HeavyKeeper deskonposizio esponentzialaren algoritmoa gauzatzen duena.

Tamaina finkoko SoA ontzi-taula bidez biltegiratzen ditu fingerprintak eta kontuak, muga-jaumiko pileta minimoarekin Top-K mantenduz; giltza-hotzen idazketan zero-aleroketa egiten du.

[fearless_simd](https://crates.io/crates/fearless_simd) bidez deskonposizio multzoa eta estimazio multzoa azeleratzeko eustena; hashtzeak [ihash](https://crates.io/crates/ihash) erabiltzen du.

${ ./bench.md }

## Ezaugarriak

- Memoria-erabilera finkoa: ontzi-taulak `fp_li` eta `count_li` bereizita gordetzen ditu; taularen edukiera eta Top-K zirrikituak sortzean zehazten dira.
- Deskonposizio esponentziala: konpilazioan taula-eratzaile finko bidez kalkulatzen da deskonposizio-probabilitatea; `xorshift64*` ausazko-iturri determinista barnekoa du, eta exekuzioan ez du puntu flotagarrikerik egiten.
- Giltza-hotzen zero-aleroketa: giltzaren byte-kopia soilik esleitzen da muga-jaumiko pileta minimoan sartzen edo ordezten denean.
- Portagarritasun bektoriala: `fearless_simd` bidez egiten ditu erdibizitza-multzoak eta maiztasun-estimazio multzoak; `std` desaktibatuta dagoenean automatikoki itzultzen da inplementazio eskalarra.
- Kode arriskutsurik gabea: Rust huts eta seguruz idatzita; muturreko parametroak automatikoki mugatzen dira, eta ez du panic-rik eragiten.

## Erabilera-adibidea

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

  // Taularen edukiera finkoa, pileta-muga eta giltza bakoitzaren estimazioa erakusten ditu
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Aurrekalkulatutako hashtzen talde baten estimazio multzokoa egiten du
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Giltza berok kontuaren arabera beheranzko ordenan erakusten ditu
  println!("top_li        : {:?}", tracker.top_li());

  // Erdibizitza osoa egiten du, eta garbitu eta berrerabiltzen du
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Interfazearen azalpena

- `HeavyKeeper::new(k, width, depth)`: Top-K goi-muga, ontzi-zabalera eta errenada-kopuru zehatzeko jarraitzaileria sortzen du; zabalera eta errenada-kopurua automatikoki mugatzen dira, eta zabalera biaren potentziara goranzko biribildzen da.
- `HeavyKeeper::with_k(k)`: L1 residentzia-lehenetsiaren konfigurazioarekin sortzen du jarraitzaileria.
- `record(key)`: hashtze kalkulatzen du eta giltzaren agerpen bat erregistratzen du; gaur egungo maiztasun-estimatua itzultzen du.
- `record_with_hash(hash, key)`: aurrekalkulatutako hashtzearekin giltzaren agerpena erregistratzen du; pileta minimoa soilik erabiltzen du Top-K-n sartu daitekeenean.
- `record_hash(hash)`: ontzi-taulako kontuak soilik eguneratzen ditu, Top-K pileta ukitu gabe.
- `estimate(key)`: giltzaren gaur egungo maiztasun-estimatua itzultzen du.
- `estimate_hash(hash)`: aurrekalkulatutako hashtzearekin maiztasun-estimatua itzultzen du.
- `estimate_batch(hash_li, out)`: aurrelau-eremuko hashtzen maiztasunak bektorialki estimatzen ditu.
- `decay_all()`: `fearless_simd` erabiliz, ontzi-kontuak eta Top-K kontuak guztiz eskasera murrizten ditu, eta zerora iritsitako sarrerak kentzen ditu.
- `decay_all_scalar()`: erreferentzia-espilarreko inplementazioaren erdibizitza osoa, konparazio eta egiaztapenerako.
- `top_li()`: estimatutako maiztasunaren arabera beheranzko ordenan dauden giltza-beroetako zatia eta kontuak itzultzen ditu.
- `min_top_count()`: pileta minimoa beteta badago, haren kontu txikiena itzultzen du; beteta ez bada edo goi-muga zero bada, zero itzultzen du.
- `clear()`: ontzi-taula, Top-K eta ausazko-iturriaren egoera garbitzen ditu.
- `memory_bytes()`: ontzi-taularen eta Top-K zirrikituen byte-kapasitate finkoa itzultzen du; gordetako giltza-beroen luzera aldatzeko byte-ak ez ditu barne.
