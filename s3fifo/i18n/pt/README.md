# s3fifo

Cache de memória single-thread S3-FIFO com contagem por peso em bytes e proteção contra poluição por varredura.

Baseado na estrutura de três filas do S3-FIFO (a fila small absorve varreduras sequenciais descartáveis, a fila main mantém itens hot de alta frequência e a fila ghost registra resumos dos itens removidos da small para permitir promoção direta em um novo acesso), mantendo rigorosamente o total de bytes ocupados dentro do limite durante gravações e remoções. Internamente, utiliza índice de hash único, filas duplas intrusivas e reutilização de slots, evitando clonagem de chaves e recálculo de hash nos caminhos críticos.

## Exemplo de uso

```rust
use s3fifo::S3Fifo;

fn main() {
  // Cria um cache com limite máximo de 1000 bytes (fila small com cerca de 100 bytes, fila main com cerca de 900 bytes).
  let mut cache = S3Fifo::new(1000);

  // Insere itens hot e eleva a frequência de acesso via get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek apenas lê o valor, sem aumentar a frequência de acesso.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Uma única varredura sequencial preenche a fila small sem remover os itens hot da main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Reduz o orçamento em tempo de execução; o excedente é removido imediatamente conforme a política.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Remove itens ativamente e esvazia o cache.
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

## Descrição da interface

- `S3Fifo::new`: Cria uma instância de cache com o orçamento máximo de bytes especificado (limite inferior de 1 byte).
- `max_byte` e `used_byte`: Consultam o limite atual do orçamento e a quantidade de bytes ocupados.
- `len` e `is_empty`: Consultam a quantidade atual de itens ativos e se o cache está vazio.
- `set_max_byte`: Ajusta dinamicamente o orçamento de bytes e remove imediatamente os itens excedentes.
- `get` e `peek`: Leem o valor do cache; `get` incrementa a contagem de frequência, `peek` não altera o estado de remoção.
- `insert`: Insere ou sobrescreve um item com `weight_byte` explícito; se um único item exceder o limite, remove a chave antiga e retorna `false`.
- `remove` e `clear`: Removem a chave especificada e liberam a contagem de bytes, ou esvaziam todos os itens e os registros de ghost.

## Dependências

- [ihash](https://crates.io/crates/ihash)
