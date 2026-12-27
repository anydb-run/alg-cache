# heavy_keeper

Rastreador de claves calentes residente en memoria para entornos `no_std`, que implementa o algoritmo de decaemento exponencial de HeavyKeeper.

Almacena identificadores e contaxes nunha táboa SoA de tamaño fixo e mantén o Top-K mediante un montículo mínimo acoutado; as escrituras de claves frías teñen cero asignacións de montículo.

Permite acelerar mediante [fearless_simd](https://crates.io/crates/fearless_simd) o decaemento e a estimación por lotes; o cálculo de hashes emprega [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Características

- Consumo de memoria fixo: a táboa de cubos almacena por separado `fp_li` e `count_li`, e a capacidade da táboa e as prazas do Top-K determínanse na creación
- Decaemento exponencial: calcula mediante táboas de consulta de punto fixo en tempo de compilación as probabilidades de decaemento; inclúe unha fonte determinista de pseudoaleatoriedade `xorshift64*` e non realiza operacións con punto flotante en tempo de execución
- Cero asignacións para claves frías: só se asigna unha copia dos bytes da clave cando esta entra ou substitúe un elemento no montículo mínimo acoutado
- Vectorización portátil: executa mediante `fearless_simd` o decaemento por semivida e a estimación de frecuencia por lotes; ao desactivar `std`, volve automaticamente a unha implementación escalar
- Sen código inseguro: escrito integramente en Rust seguro; os parámetros nos límites de excepción redúndense automaticamente e non provoca ningún pánico

## Exemplo de uso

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

  // Mostra a capacidade fixa da táboa, o limiar do montículo e o valor estimado por clave
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Estima por lotes un conxunto de hashes precalculados
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Mostra as claves calentes en orde decrecente segundo o seu contaxe
  println!("top_li        : {:?}", tracker.top_li());

  // Aplica a semivida a todo o estado e limpa para reutilizalo
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Descrición da interface

- `HeavyKeeper::new(k, width, depth)`: crea un rastreador co límite Top-K, a anchura dos cubos e o número de liñas especificados; a anchura e o número de liñas redúndense automaticamente, e a anchura redóndase cara arriba á potencia de dous seguinte
- `HeavyKeeper::with_k(k)`: crea un rastreador coa configuración predeterminada de permanencia L1
- `record(key)`: calcula o hash e rexistra unha aparición da clave; devolve a frecuencia estimada actual
- `record_with_hash(hash, key)`: rexistra unha aparición da clave cun hash precalculado; só accede ao montículo mínimo cando a clave podería entrar no Top-K
- `record_hash(hash)`: actualiza unicamente o contaxe da táboa de cubos, sen tocar o montículo Top-K
- `estimate(key)`: devolve a frecuencia estimada actual da clave
- `estimate_hash(hash)`: devolve a frecuencia estimada a partir dun hash precalculado
- `estimate_batch(hash_li, out)`: realiza estimacións vectorizadas por lotes das frecuencias de hashes dentro dun intervalo de prefijos comúns
- `decay_all()`: mediante `fearless_simd`, despraza cara á dereita e reduce á metade os contaxes dos cubos e do Top-K, e elimina as entradas que quedaron a cero
- `decay_all_scalar()`: implementación de referencia escalar para aplicar a semivida a todo o estado, destinada a fins de comparación e validación
- `top_li()`: devolve unha fatixa das claves calentes ordenadas por frecuencia estimada decrecente, xunto cos seus contaxes
- `min_top_count()`: devolve o contaxe mínimo do montículo mínimo cando está cheo; se non o está ou o límite é cero, devolve cero
- `clear()`: limpa a táboa de cubos, o Top-K e o estado da fonte de aleatoriedade
- `memory_bytes()`: devolve a capacidade fixa en bytes da táboa de cubos e das prazas do Top-K, sen incluír o contido de lonxitude variable das claves calentes xa reservadas
