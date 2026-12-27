# tinylfu

Filtro de admissão por frequência TinyLFU com memória constante, baseado em esboço de contagem mínima, filtro de Bloom guardião e decaimento periódico por metação, que intercepta tráfego de varredura única com overhead de memória extremamente baixo, elevando a taxa de acerto do cache.

Suporta execução em ambientes sem biblioteca padrão; o decaimento por metação e a limpeza são acelerados por instruções vetoriais do [fearless_simd](https://crates.io/crates/fearless_simd), e o hash de chaves brutas é fornecido por [ihash](https://crates.io/crates/ihash), com zero código inseguro em todo o processo.

${ ./bench.md }

## Demonstração de uso

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inicializa o filtro para cerca de 1024 itens ativos.
  let mut filter = TinyLfu::new(1024);

  // Registra chaves quentes múltiplas vezes e chaves frias uma vez.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Consulta a estimativa de frequência de um item individual.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Admite somente quando a frequência candidata é estritamente maior que a do item eliminado.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Registra e consulta em lote chaves com hash pré-computado.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Reduz o esboço pela metade usando instruções vetoriais e limpa o filtro de Bloom guardião.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Descrição da interface

- `TinyLfu::new`: deriva automaticamente a largura do esboço, a largura de bits do guardião e o limiar de metação a partir da escala esperada de chaves quentes.
- `TinyLfu::with_params`: especifica explicitamente a largura do esboço, a largura de bits do guardião e o limiar de decaimento; arredonda automaticamente para cima à potência de dois mais próxima e trata com segurança valores nulos ou parâmetros muito pequenos; quando a largura de bits do guardião é zero, o filtro do guardião é omitido, e quando o limiar é zero, a metação automática é desativada.
- `record_hash`, `record_key`: registra uma única visita e retorna a estimativa de frequência atual após saturação.
- `record_batch`: registra em lote chaves com hash pré-computado; nos intervalos que não disparam a janela de decaimento, utiliza o caminho rápido entrelaçado.
- `estimate_hash`, `estimate_key`: consulta a estimativa de frequência atual de um item individual.
- `estimate_batch`: consulta em lote, de forma entrelaçada, a estimativa de frequência do prefixo sobreposto de duas fatias.
- `admit_hash`, `admit_key`: retorna verdadeiro quando a frequência candidata é estritamente maior que a do item eliminado.
- `reset`: reduz pela metade todos os contadores do esboço usando instruções vetoriais, zera o filtro de Bloom guardião e reduz pela metade o contador de amostragem.
- `clear`: zera o esboço, o filtro de Bloom guardião e o contador de amostragem.
- `memory_bytes`: retorna o número de bytes de memória heap ocupados pelos buffers do esboço e do guardião.

## Pontos de projeto

- A contagem de frequência utiliza contadores saturados de quatro bits, com limite fixo de quinze, para evitar que chaves quentes monopolizem por longos períodos e manter o consumo de memória mínimo.
- Cada bloco de oito bytes empacota quatro linhas de contadores; uma única consulta e atualização caem na mesma linha de cache, enquanto externamente é apresentada como um array contíguo de bytes para combinar com a metação vetorial.
- O filtro de Bloom guardião intercepta chaves em sua primeira aparição, evitando que dados de varredura única contaminem o esboço principal; é zerado em sincronia com a metação.
- O recurso `std` é ativado por padrão para detectar dinamicamente o conjunto de instruções vetoriais; ao desativar os recursos padrão, recua para um caminho escalar puramente seguro, mantendo compatibilidade total com ambientes sem biblioteca padrão.
