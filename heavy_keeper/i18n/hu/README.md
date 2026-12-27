# heavy_keeper

`no_std` környezetekre szánt, állandó memóriát használó forrókulcs-nyomonkövető, amely a HeavyKeeper exponenciális lecsengési algoritmusát valósítja meg.

Fix méretű SoA-hordótablellában tárolja az ujjlenyomatokat és a számlálókat, korlátozott méretű minimális halommal fenntartja a Top-K-t; hideg kulcsok beírásakor nulla halom-allokációval dolgozik.

Tömeges lecsengést és tömeges becslést támogat a [fearless_simd](https://crates.io/crates/fearless_simd) gyorsításával; a hash-kiszámításhoz az [ihash](https://crates.io/crates/ihash) kerül felhasználásra.

${ ./bench.md }

## Jellemzők

- Fix memóriaigény: a hordótablella `fp_li` és `count_li` mezők szerint külön tárol; a tábla kapacitása és a Top-K helyei létrehozáskor meghatározottak.
- Exponenciális lecsengés: a lecsengési valószínűséget fordítási időben rögzített pontosságú táblázatból számítja ki; beépített determinisztikus `xorshift64*` pszeudováletlen-forrást használ, futás közben nincs lebegőpontos művelet.
- Hideg kulcsok nulla allokáció: a kulcsbájtok másolata csak akkor kerül allokálásra, amikor egy kulcs bekerül a korlátozott méretű minimális halomba, vagy felcseréli annak egy elemét.
- Hordozható vektorizálás: a `fearless_simd` segítségével végzi a tömeges félidő-lecsengést és a tömeges gyakoriságbecslést; `std` kikapcsolásakor automatikusan a skaláris megvalósításra válthat.
- Nincs veszélyes kód: tisztán biztonságos Rust-ban íródott; a kivételes határértékek paramétereit automatikusan korlátozza, pánikot nem vált ki.

## Használati példa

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

  // A fix tábla kapacitás, a halomküszöb és egy kulcs becslési értékének kiírása
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Egy előre kiszámított hash-csoport tömeges becslése
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // A forrókulcsok számláló szerinti csökkenő sorrendben történő kiírása
  println!("top_li        : {:?}", tracker.top_li());

  // Egységes félidő-lecsengés, majd kiürítés és újrahasznosítás
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Felületi ismertető

- `HeavyKeeper::new(k, width, depth)`: a megadott Top-K-felső korlát, hordószélesség és sorszámszerint létrehoz egy nyomon követőt; a szélességet és a sorszámot automatikusan korlátozza, a szélességet felfelé kerekíti a legközelebbi hatványra.
- `HeavyKeeper::with_k(k)`: az alapértelmezett L1-megmaradási konfigurációval hoz létre nyomon követőt.
- `record(key)`: kiszámítja a hash-t, rögzíti a kulcs egy előfordulását, és visszaadja az aktuális becsült gyakoriságot.
- `record_with_hash(hash, key)`: előre kiszámított hash alapján rögzíti a kulcs előfordulását; a minimális halomhoz csak akkor fér hozzá, ha a kulcs valószínűleg bekerül a Top-K-ba.
- `record_hash(hash)`: csak a hordótablella számlálóját frissíti, a Top-K halomhoz nem nyúl.
- `estimate(key)`: visszaadja a kulcs aktuális becsült gyakoriságát.
- `estimate_hash(hash)`: az előre kiszámított hash alapján adja vissza a becsült gyakoriságot.
- `estimate_batch(hash_li, out)`: vektorizáltan becsli meg a közös előtag tartományába eső hash-ek gyakoriságát.
- `decay_all()`: a `fearless_simd` segítségével a hordó- és a Top-K-számlálókat egységesen felezéssel csökkenti, majd eltávolítja a nullára csökkent elemeket.
- `decay_all_scalar()`: skaláris referenciaimplementációs egységes félidő-lecsengés, összehasonlító ellenőrzésre szolgál.
- `top_li()`: a becsült gyakoriság szerint csökkenően rendezett forrókulcs-szeletet és a hozzá tartozó számlálókat adja vissza.
- `min_top_count()`: a megtelt minimális halom legkisebb számlálóját adja vissza; ha a halom nem telt meg, vagy a felső korlát nulla, nullát ad vissza.
- `clear()`: kiüríti a hordótablellát, a Top-K-t és a véletlen-forrás állapotát.
- `memory_bytes()`: a hordótablella és a Top-K helyek fix bájtkapacitását adja vissza, a már lefoglalt forrókulcsok változó hosszúságú bájttartalmát nem számítva.
