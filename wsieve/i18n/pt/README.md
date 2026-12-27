# wsieve

Biblioteca de cache compacta com duplo limite (número de entradas e peso total) baseada no algoritmo de descarte SIEVE (NSDI 2024), compatível com `no_std` e `alloc`.

Internamente, utiliza um único array de slots para armazenar chaves, valores, pesos, marcadores de acesso e links da fila, combinado com a `HashTable<u32>` do [hashbrown](https://crates.io/crates/hashbrown) e o `IHasher` do [ihash](https://crates.io/crates/ihash) para indexar slots. Cada chave é armazenada apenas uma vez; em acertos de leitura, apenas o bit `visited` é definido, sem mover nós da lista encadeada; o cursor de descarte `hand` varre do mais antigo ao mais recente, oferecendo uma segunda chance às entradas já acessadas.

## Avaliação de desempenho

O ambiente de avaliação é um Apple M2 Max, utilizando o perfil de configuração `bench` (otimizado com linkagem completa habilitada), comparando com uma LRU de lista duplamente encadeada sobre a mesma tabela hash subjacente, sob distribuição Zipf (espaço de chaves oito vezes a capacidade, duzentas mil operações).

- Capacidade 4096, limite de peso 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), taxa de falha 23,39%
  - LRU: 11,84 ns/op (84,44 Mops/s), taxa de falha 26,88%
  - Razão de tempo: 1,00x, redução de 3,49 pontos percentuais na taxa de falha
- Capacidade 163
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), taxa de não acerto 24,42%
  - LRU: 12,36 ns/op (80,90 Mops/s), taxa de não acerto 25,40%
  - Aceleração: 1,06×, redução da taxa de não acerto em 0,98 pontos percentuais

## Características

- Mantém rigorosamente a dupla invariante `len() <= max_entry()` e `weight() <= max_weight()`
- A construção rejeita limites nulos e limites de entrada que ultrapassem `u32::MAX`; a gravação ou atualização rejeita pesos que ultrapassem `max_weight` e, em caso de falha, não altera o estado existente da cache
- O caminho de acerto não realiza reordenação de lista encadeada nem alocação adicional em heap; suporta consulta por chave emprestada
- Fornece a interface de escrita com callback `insert_on_evict`, evitando alocar `Vec` no caminho de substituição de alta frequência
- Suporta entradas com peso zero, ainda assim sujeitas ao limite de entradas
- Reutiliza memória por meio de uma lista encadeada de slots ociosos; `shrink_to_fit` pode recuperar slots vazios no final e comprimir o índice
- Implementação em Rust puramente seguro, sem nenhum bloco `unsafe`

## Demonstração de uso

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Marca page:1 como acessado; a varredura de substituição lhe reserva uma segunda chance.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Após inserir page:4, o peso total excede o limite (1200 > 1024), substituindo o não acessado page:2.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Escritas que ultrapassem o limite de peso são rejeitadas e não alteram as entradas existentes.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Descrição da interface

- `WSieve`: corpo principal da cache
  - Construção e estado: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Consulta: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Escrita e remoção: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: resultado de retorno de `insert`, contendo `replaced` e `evicted_li`
- `Iter`: iterador que percorre as entradas residentes por ordem do mais recente ao mais antigo, sem alterar os marcadores de acesso
- `Error`: enumeração de erros (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implementa `Display` e `core::error::Error`
