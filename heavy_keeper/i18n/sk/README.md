# heavy_keeper

Sledovač populárnych kľúčov v pamäti pre prostredie `no_std`, implementujúci algoritmus exponenciálneho úbytku HeavyKeeper.

Odtlačky a počty sa ukladajú do tabuľky SoA s pevnou veľkosťou; ohraničený minimálny hald udržiava Top-K; zápis chladných kľúčov nevyžaduje žiadnu alokáciu v halde.

Podporuje zrýchlenie hromadného úbytku a hromadného odhadu prostredníctvom [fearless_simd](https://crates.io/crates/fearless_simd); na výpočet hashov sa používa [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Funkcionality

- Pevná pamäťová záťaž: tabuľka kôšikov ukladá `fp_li` a `count_li` oddelene; kapacita tabuľky a počet slotov Top-K sa určujú pri vytvorení
- Exponenciálny úbytok: pravdepodobnosť úbytku sa počas kompilácie vypočíta pomocou tabuľky pevných hodnôt; integrovaný deterministický pseudonáhodný zdroj `xorshift64*`; počas behu sa nepoužívajú operácie s pohyblivou rádovou čiarkou
- Nulová alokácia chladných kľúčov: kópie bajtov kľúča sa alokujú iba vtedy, keď kľúč vstúpi do ohraničeného minimálneho haldu alebo niečo v ňom nahradí
- Prenosná vektorizácia: hromadný úbytok s polovičnou životnosťou a hromadný odhad frekvencií sa vykonávajú prostredníctvom `fearless_simd`; pri vypnutom `std` sa automaticky prepne na skalárnu implementáciu
- Žiadny nebezpečný kód: napísané výlučne v bezpečnom Ruste, parametre na hraniciach sa automaticky ohraničia, nevzniká panika

## Ukážka použitia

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

  // Vypíše pevnú kapacitu tabuľky, prahovú hodnotu haldu a odhadovanú hodnotu jedného kľúča
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Hromadný odhad skupiny vopred vypočítaných hashov
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Vypíše populárne kľúče zostupne podľa počtu výskytov
  println!("top_li        : {:?}", tracker.top_li());

  // Globálny úbytok s polovičnou životnosťou, vyprázdnenie a opätovné použitie
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Popis rozhrania

- `HeavyKeeper::new(k, width, depth)`: vytvorí sledovač s určeným horným limitom Top-K, šírkou kôšika a počtom riadkov; šírka a počet riadkov sa automaticky ohraničia, šírka sa zaokrúhli nahor na mocninu dvojky
- `HeavyKeeper::with_k(k)`：Vytvorí sledovač s predvolenou konfiguráciou rezidenčnosti L1
- `record(key)`：Vypočíta hash a zaznamená jeden výskyt kľúča, vráti aktuálnu odhadovanú frekvenciu
- `record_with_hash(hash, key)`：Zaznamená výskyt kľúča pomocou vopred vypočítaného hasha; k minimálnej hromade pristúpi iba v prípade, že by mohol vstúpiť do Top-K
- `record_hash(hash)`：Aktualizuje iba počty v tabuľke košov, bez zásahu do hromady Top-K
- `estimate(key)`：Vráti aktuálnu odhadovanú frekvenciu kľúča
- `estimate_hash(hash)`：Vráti odhadovanú frekvenciu na základe vopred vypočítaného hasha
- `estimate_batch(hash_li, out)`：Vektorovo hromadne odhadne frekvencie hashov v rozsahu spoločných prefíkov
- `decay_all()`：Pomocou `fearless_simd` posunie počty košov aj počty Top-K o jednu pozíciu doprava, čím ich zníži na polovicu, a odstráni položky s nulovou hodnotou
- `decay_all_scalar()`：Celkové polčasové zníženie v skalárnej referenčnej implementácii, slúžiace na porovnávaciu validáciu
- `top_li()`：Vráti rez populárnych kľúčov zoradených zostupne podľa odhadovanej frekvencie spolu s ich počtami
- `min_top_count()`：Vráti najmenší počet v plnej minimálnej hromade; ak nie je plná alebo je horná hranica nulová, vráti nulu
- `clear()`：Vymaže tabuľku košov, Top-K aj stav náhodného zdroja
- `memory_bytes()`：Vráti pevnú kapacitu v bajtoch tabuľky košov a slotov Top-K, neobsahuje obsah premennej dĺžky v bajtoch pre rezervované populárne kľúče
