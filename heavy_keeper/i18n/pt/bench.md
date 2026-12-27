## Avaliação de desempenho

O ambiente de avaliação é um Apple M2 Max, utilizando o perfil de configuração `bench` (otimizações para linkagem completa ativadas) em testes reais. Todos os caminhos foram verificados quanto à consistência do fingerprint por meio de resultados determinísticos.

- `record_hash`: 8,24 ns/op, p99 9,58 ns, vazão de 121,35 M op/s
- `estimate_hash`: 4,70 ns/op, p99 4,77 ns, vazão de 212,62 M op/s
- `estimate_batch`: 2,47 ns/op, p99 2,60 ns, vazão de 404,99 M op/s
- Caminho vetorial de `decay_all`: 0,05 ns/slot, vazão de 19786,60 M op/s
- Caminho escalar de `decay_all`: 0,05 ns/slot, vazão de 20125,91 M op/s (o compilador vetoriza automaticamente; ambos são limitados pela largura de banda do cache L1)
- Consumo de memória constante: 34816 B
