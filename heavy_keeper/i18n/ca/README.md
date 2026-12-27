# heavy_keeper

Rastreador de claus calentes resident en memòria, destinat a entorns `no_std`, que implementa l'algoritme de decaïment exponencial de HeavyKeeper.

Emmagatzema empremtes i recomptes en una taula de galledes SoA de mida fixa i manté el Top-K mitjançant un heap mínim acotat; l'escriptura de claus fredes no genera cap assignació al heap.

Admet accelerar el decaïment per lots i l'estimació per lots mitjançant [fearless_simd](https://crates.io/crates/fearless_simd); el càlcul d'hash utilitza [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Característiques

- Ocupació de memòria fixa: la taula de galledes emmagatzema per separat `fp_li` i `count_li`, i tant la capacitat de la taula com les posicions del Top-K es determinen en el moment de la creació
- Decaïment exponencial: les probabilitats de decaïment es calculen en temps de compilació mitjançant una taula de consulta de punt fix; incorpora una font de pseudoaleatoris determinista `xorshift64*` i no es fan operacions en coma flotant en temps d'execució
- Zero assignacions per a claus fredes: només s'assignen còpies dels bytes de la clau quan aquesta entra o substitueix un element al heap mínim acotat
- Vectorització portable: executa el decaïment per semivida per lots i l'estimació de freqüència per lots mitjançant `fearless_simd`; quan `std` està desactivat, passa automàticament a una implementació escalar
- Zero codi insegur: escrit íntegrament en Rust segur; els paràmetres en límits excepcionals es limiten automàticament i no es desencadena cap pànic

## Demostració d'ús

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

  // Mostra la capacitat fixa de la taula, el llindar del heap i el valor estimat per clau
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Estima per lots un conjunt d'hashs precalculats
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Mostra les claus calentes en ordre decreixent segons el recompte
  println!("top_li        : {:?}", tracker.top_li());

  // Aplica una semivida global i esborra l'estat per reutilitzar-lo
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Documentació de la interfície

- `HeavyKeeper::new(k, width, depth)`: crea un rastreador amb el límit Top-K, l'amplada de les galledes i el nombre de files especificats; l'amplada i el nombre de files es limiten automàticament, i l'amplada s'arrodoneix cap amunt a una potència de dos
- `HeavyKeeper::with_k(k)`: crea un rastreador amb la configuració predeterminada de residència L1
- `record(key)`: calcula l'hash i registra una aparició de la clau; retorna la freqüència estimada actual
- `record_with_hash(hash, key)`: registra una aparició de la clau mitjançant un hash precalculat; només accedeix al heap mínim si la clau podria entrar al Top-K
- `record_hash(hash)`: actualitza únicament els recomptes de la taula de galledes, sense tocar el heap Top-K
- `estimate(key)`: retorna la freqüència estimada actual de la clau
- `estimate_hash(hash)`: retorna la freqüència estimada a partir d'un hash precalculat
- `estimate_batch(hash_li, out)`: estima per vectorització les freqüències dels hashs dins d'un rang de prefixos comuns
- `decay_all()`: utilitza `fearless_simd` per desplaçar cap a la dreta i reduir a la meitat tots els recomptes de les galledes i del Top-K, i elimina les entrades que queden a zero
- `decay_all_scalar()`: implementació de referència escalar per a la semivida global, destinada a la validació comparativa
- `top_li()`: retorna una porció de claus calentes ordenades en ordre decreixent segons la freqüència estimada, juntament amb els seus recomptes
- `min_top_count()`: retorna el recompte mínim del heap mínim quan està ple; si no està ple o el límit és zero, retorna zero
- `clear()`: esborra la taula de galledes, el Top-K i l'estat de la font d'aleatorietat
- `memory_bytes()`: retorna la capacitat fixa en bytes de la taula de galledes i de les posicions del Top-K, sense incloure els bytes de longitud variable reservats per a les claus calentes
