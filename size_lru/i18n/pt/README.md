# size_lru

Armazena objetos de tamanho variável em cache com base num orçamento de bytes. O LHD prioriza a eliminação das entradas com menor número esperado de acertos por byte, com base nos intervalos de acesso recentes e no histórico de acertos.

O armazenamento de objetos pode usá-lo para armazenar em cache metadados ou fragmentos populares. A chave do cache deve incluir a versão do objeto e a localização do fragmento, para evitar que leituras posteriores recuperem conteúdo antigo após uma gravação de substituição.

## Uso

O código completo e executável está disponível em [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Antes da eliminação, é possível ler o valor que será removido
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Eliminando key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // Escreva mais uma entrada para acionar a eliminação
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parâmetro de tamanho

O `size` do `set` indica o número de bytes ocupados pelo próprio valor. O cache adiciona automaticamente um custo fixo de `ENTRY_OVERHEAD` (96 bytes) a cada registro e o inclui no orçamento.

Quando o tamanho de um único registro, incluindo o custo adicional, excede o orçamento, ele não é gravado. Se a chave já existir, a entrada antiga é removida e o callback é acionado.

O orçamento restringe apenas o total contabilizado das entradas. O espaço reservado pelo contêiner, as tabelas de estatísticas e as alocações de heap não declaradas afetam o uso real de memória. Ao armazenar objetos grandes em cache, é possível cobrar por fragmentos, evitando o truncamento de comprimentos que excedam o intervalo de `u32`.

## Callback de eliminação

`OnRm` é acionado antes da exclusão ou eliminação, permitindo ler o valor que será removido por meio de `cache.peek(key)`. O callback recebe apenas uma referência de leitura do cache e não pode modificar seu estado. Gravações de substituição que cabem no orçamento não acionam o callback.

Se não for necessário um callback, use `Lhd::new(max)`. O callback padrão `NoOnRm` não realiza nenhuma ação adicional.

## Interface

- `Lhd::new(max)`: cria um cache com o orçamento de bytes especificado.
- `Lhd::with_on_rm(max, on_rm)`: cria um cache com um callback de exclusão.
- `get(&mut self, key)`: lê o valor e atualiza as estatísticas de acerto.
- `peek(&self, key)`: lê o valor sem atualizar as estatísticas de acerto.
- `set(&mut self, key, val, size)`: grava ou atualiza uma entrada, eliminando outras se o orçamento for excedido.
- `rm(&mut self, key)`: exclui uma entrada pela chave.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: consultam ou ajustam dinamicamente o orçamento de bytes (a redução do orçamento aciona imediatamente a eliminação pelo LHD e o `OnRm`), além de retornarem o número de entradas e informarem se o cache está vazio.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: amostragem de memória livre entre plataformas (no Linux, combina cgroup v2 e `/proc/meminfo`; no macOS, lê `host_statistics64`) e controlador adaptativo de capacidade com limitação por limites superior e inferior, divisão uniforme por fragmentos e debounce com histerese.
- `SizeLru`: interface genérica de cache, implementada tanto por `Lhd` quanto por `NoCache`.
- `NoCache`: cache que não realiza nenhuma operação, podendo ser usado para desativar o cache em código genérico ou como linha de base.
- `ENTRY_OVERHEAD`: constante que representa o custo fixo de cada registro.

## Projeto

- Separa metadados quentes de cargas úteis frias. Durante a eliminação por amostragem, são percorridos apenas arrays de metadados de 16 bytes por entrada, reduzindo as falhas de linha de cache.
- O índice combina um hash de 32 bits e um slot de 32 bits em um único `u64`. A chave é armazenada apenas na carga útil, evitando clonagens repetidas. A sondagem linear, combinada com a exclusão por deslocamento para trás, evita o acúmulo de lápides.
- A carga útil armazena o hash da chave, eliminando a necessidade de reescanear o caminho do objeto durante a eliminação ou a movimentação de entradas do final.
- No início, é compartilhada uma tabela de densidade somente leitura. Arrays de acertos, eliminações e densidade são alocados conforme necessário para cada categoria de idade. O decaimento periódico afeta apenas as categorias habilitadas.
- Em caches pequenos, as candidatas são percorridas; em caches grandes, são amostradas aleatoriamente, com no máximo 256 entradas comparadas. A verificação pode ser interrompida assim que uma densidade zero for encontrada. Ao expandir uma entrada existente, ela é primeiro removida do conjunto de candidatas para evitar ser eliminada imediatamente.

## Complexidade

Quando a distribuição do hash é uniforme e o comprimento das chaves é fixo, o tempo esperado para consultas e exclusões é O(1). Uma gravação que elimina e entradas tem um tempo amortizado esperado de O(1 + e). Chaves longas exigem ainda o custo de hash e comparação; callbacks, destruição e atualizações estatísticas periódicas também afetam a latência de cada operação.

O consumo de memória dos arrays contíguos e do índice é proporcional ao número máximo histórico de entradas, mantendo a capacidade após as exclusões. Cada array de estatísticas ocupa 16 KiB; com todos habilitados, cada instância consome um total de 672 KiB.

Depende de [fastrand](https://crates.io/crates/fastrand) para amostragem e de [ihash](https://crates.io/crates/ihash) para cálculo de hash.

## Contexto

Em 1966, László Bélády propôs a estratégia ideal de eliminação de cache MIN/OPT: eliminar a entrada cuja próxima utilização ocorrerá mais tarde no futuro. Essa estratégia requer o conhecimento antecipado das solicitações futuras e, por isso, não pode ser implementada diretamente.

Em 2018, Nathan Beckmann e outros publicaram no NSDI o artigo [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), no qual modelaram a eliminação de cache como um problema de otimização para maximizar o número de acertos com memória fixa. Eles estimaram o número esperado de acertos com base no histórico de acessos, dividiram esse valor pelo tamanho da entrada para obter a densidade de acertos e, com base nela, selecionaram o objeto a ser eliminado.
