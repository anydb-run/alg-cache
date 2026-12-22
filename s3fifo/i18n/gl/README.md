# s3fifo

Caché de memoria S3-FIFO de fío único, resistente á contaminación por escaneo e cobrada por peso en bytes.

Baseado na estrutura de tres colas de S3-FIFO (a cola small absorbe escaneos secuenciais puntuais, a cola main conserva as entradas candentes de alta frecuencia, e a cola ghost rexistra resumos das entradas expulsadas de small para permitir unha promoción directa ante novos accesos), mantén estritamente durante as escritas e expulsións que o uso total en bytes non exceda o límite. Internamente emprega un único índice de hash, colas bidireccionais invasivas e reutilización de espazos, evitando a clonación de chaves e os cálculos de hash duplicados nas rutas candentes.

## Exemplo de uso

```rust
use s3fifo::S3Fifo;

fn main() {
  // Crea unha caché cun límite de 1000 bytes (a cola small ocupa uns 100 bytes e a cola main, uns 900).
  let mut cache = S3Fifo::new(1000);

  // Insire entradas candentes e aumenta a súa frecuencia de acceso mediante get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek só le o valor e non incrementa a frecuencia de acceso.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Un escaneo secuencial único enche a cola small sen expulsar as entradas candentes de main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Redúcese a contía orzamentaria durante a execución; o exceso expúlsase de inmediato segundo a política.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Elimínanse entradas e baleírase a caché.
  let removed = cache.remove(&3);
  println!("removed key 3: {removed:?}");
  cache.clear();
  println!(
    "after clear -> empty: {}, used_byte: {}",
    cache.is_empty(),
    cache.used_byte()
  );
}
```

## Descrición da interface

- `S3Fifo::new`: crea unha instancia de caché cun orzamento máximo de bytes especificado (mínimo de 1 byte).
- `max_byte` e `used_byte`: consultan o límite actual do orzamento e os bytes xa ocupados.
- `len` e `is_empty`: consultan o número actual de entradas activas e se a caché está baleira.
- `set_max_byte`: axusta dinamicamente o orzamento en bytes e expulsa de inmediato as entradas que o excedan.
- `get` e `peek`: leen o valor da caché; `get` incrementa a contaxe de frecuencia, mentres que `peek` non modifica o estado de expulsión.
- `insert`: insire ou substitúe unha entrada segundo o `weight_byte` explícito; se unha entrada excede o límite, elimínase a clave antiga e devólvese `false`.
- `remove` e `clear`: eliminan a clave especificada e liberan a contaxe de bytes, ou baleiran todas as entradas e os rexistros de ghost.

## Dependencias

- [ihash](https://crates.io/crates/ihash)
