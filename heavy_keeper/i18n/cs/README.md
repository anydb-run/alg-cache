# heavy_keeper

Sledovač klíčů s vysokou frekvencí s pevnou alokací paměti pro prostředí `no_std`, implementující algoritmus HeavyKeeper s exponenciálním útlumem.

Otisky a počty se ukládají do tabulky SoA pevné velikosti; Top-K se udržuje pomocí omezeného minimálního haldového zásobníku, zápis chladných klíčů nevyžaduje žádnou alokaci v haldě.

Podporuje zrychlení hromadného útlumu a hromadného odhadu pomocí [fearless_simd](https://crates.io/crates/fearless_simd); výpočet hashů využívá [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Funkcionality

- Pevná paměťová zátěž: tabulka ukládá `fp_li` a `count_li` odděleně; kapacita tabulky i počet slotů Top-K jsou určeny při vytvoření
- Exponenciální útlum: pravděpodobnost útlumu se počítá v době kompilace pomocí pevně bodové vyhledávací tabulky; vestavěný deterministický zdroj pseudonáhodných čísel `xorshift64*` nevyžaduje za běhu žádné operace s plovoucí řádovou čárkou
- Nulová alokace pro chladné klíče: kopie bajtů klíče se alokuje pouze tehdy, když klíč vstoupí do omezeného minimálního haldového zásobníku nebo stávající položku nahradí
- Portabilní vektorizace: pomocí `fearless_simd` provádí hromadný útlum o polovinu a hromadný odhad frekvence; při vypnutém `std` automaticky přepíná na skalární implementaci
- Žádný nebezpečný kód: celý kód je napsán výhradně v bezpečném Rustu; parametry na hranicích se automaticky omezí a nedochází k panice

## Ukázka použití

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

  // Vytiskne pevnou kapacitu tabulky, prahovou hodnotu haldy a odhadovanou hodnotu jednoho klíče
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Hromadně odhadne sadu předem vypočtených hashů
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Vytiskne klíče s vysokou frekvencí sestupně podle počtu
  println!("top_li        : {:?}", tracker.top_li());

  // Celkově provede útlum o polovinu, vyprázdní a strukturu připraví k opětovnému použití
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Popis rozhraní

- `HeavyKeeper::new(k, width, depth)`: vytvoří sledovač s daným horním limitem Top-K, šířkou sloupce a počtem řádků; šířka i počet řádků se automaticky omezí, šířka se zaokrouhlí nahoru na mocninu dvojky
- `HeavyKeeper::with_k(k)`: vytvoří sledovač s výchozí konfigurací L1 cache
- `record(key)`: vypočítá hash a zaznamená jeden výskyt klíče; vrátí aktuální odhadovanou frekvenci
- `record_with_hash(hash, key)`: zaznamená výskyt klíče pomocí předem vypočteného hashe; minimální haldový zásobník je osloven pouze tehdy, když může klíč vstoupit do Top-K
- `record_hash(hash)`: aktualizuje pouze počty v tabulce, aniž by zasahoval do haldového zásobníku Top-K
- `estimate(key)`: vrátí aktuální odhadovanou frekvenci klíče
- `estimate_hash(hash)`: vrátí odhadovanou frekvenci na základě předem vypočteného hashe
- `estimate_batch(hash_li, out)`: vektorizovaně odhadne frekvence hashů v rozsahu společných předpon
- `decay_all()`: pomocí `fearless_simd` provede hromadný útlum o polovinu (posun doprava o jeden bit) pro počty v tabulce i pro Top-K a odstraní položky, jejichž počet klesl na nulu
- `decay_all_scalar()`: skalární referenční implementace celkového útlumu o polovinu, určená ke srovnání a ověření
- `top_li()`: vrátí sekci klíčů s vysokou frekvencí a jejich počtů seřazených sestupně podle odhadované frekvence
- `min_top_count()`: vrátí nejmenší počet v plném minimálním haldovém zásobníku; pokud zásobník není plný nebo je horní limit nulový, vrátí nulu
- `clear()`: vyprázdní tabulku, Top-K i stav pseudonáhodného zdroje
- `memory_bytes()`: vrátí pevnou kapacitu v bytech pro tabulku a sloty Top-K; do tohoto údaje není zahrnuta proměnná délka bajtů již rezervovaných pro klíče s vysokou frekvencí
