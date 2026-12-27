# heavy_keeper

Rastreador de chaves quentes em memória residente para ambientes `no_std`, implementando o algoritmo HeavyKeeper de decaimento exponencial.

Armazena impressões digitais e contagens em uma tabela de buckets SoA de tamanho fixo, combinada a um heap mínimo limitado para manutenção do Top-K; escrita de chaves frias sem alocação em heap.

Suporte a aceleração de decaimento em lote e estimativa em lote via [fearless_simd](https://crates.io/crates/fearless_simd); cálculo de hash com [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Recursos

- Ocupação de memória fixa: a tabela de buckets armazena `fp_li` e `count_li` separadamente; a capacidade da tabela e os slots de Top-K são determinados na criação
- Decaimento exponencial: probabilidade de decaimento calculada em tempo de compilação por tabela de busca com ponto fixo; fonte pseudoaleatória determinística `xorshift64*` integrada; sem operações de ponto flutuante em tempo de execução
- Alocação nula para chaves frias: cópias de bytes da chave são alocadas apenas quando a chave entra ou substitui uma entrada no heap mínimo limitado
- Vetorização portátil: decaimento de meia-vida em lote e estimativa de frequência em lote via `fearless_simd`; fallback automático para implementação escalar quando `std` está desabilitado
- Sem código unsafe: escrito em Rust seguro puro; parâmetros fora dos limites são automaticamente limitados; nenhum pânico é acionado

## Demonstração de uso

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

  // Imprime a capacidade fixa da tabela, o limiar do heap e o valor estimado de uma única chave
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Estimativa em lote de um conjunto de hashes pré-computados
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Imprime as chaves quentes em ordem descendente de contagem
  println!("top_li        : {:?}", tracker.top_li());

  // Aplica meia-vida global e limpa para reuso
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Descrição da interface

- `HeavyKeeper::new(k, width, depth)`: cria um rastreador com limite de Top-K, largura e profundidade de buckets especificados; largura e profundidade são automaticamente limitadas, e a largura é arredondada para cima à potência de dois
- `HeavyKeeper::with_k(k)`: cria um rastreador com a configuração L1 residente padrão
- `record(key)`: calcula o hash e registra uma ocorrência da chave, retornando a frequência estimada atual
- `record_with_hash(hash, key)`: registra a ocorrência da chave usando um hash pré-computado; acessa o heap mínimo apenas quando a chave pode entrar no Top-K
- `record_hash(hash)`: atualiza apenas as contagens da tabela de buckets; não interage com o heap de Top-K
- `estimate(key)`: retorna a frequência estimada atual da chave
- `estimate_hash(hash)`: retorna a frequência estimada com base no hash pré-computado
- `estimate_batch(hash_li, out)`: estimativa vetorial em lote das frequências de hashes dentro do intervalo de prefixo comum
- `decay_all()`: Usa `fearless_simd` para realizar deslocamento à direita em bloco, reduzindo pela metade a contagem dos buckets e a contagem Top-K, e removendo as entradas zeradas
- `decay_all_scalar()`: Implementação de referência escalar para a meia-vida global, usada para verificação por contraste
- `top_li()`: Retorna um slice das chaves quentes ordenadas em ordem decrescente de frequência estimada, com as respectivas contagens
- `min_top_count()`: Retorna a contagem mínima do heap mínimo quando cheio; retorna zero se não estiver cheio ou se o limite superior for zero
- `clear()`: Limpa a tabela de buckets, o Top-K e o estado da fonte aleatória
- `memory_bytes()`: Retorna a capacidade fixa em bytes da tabela de buckets e dos slots Top-K, sem incluir o conteúdo de bytes de comprimento variável das chaves quentes já reservadas
