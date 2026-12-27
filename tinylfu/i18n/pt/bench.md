## Avaliação de desempenho

O ambiente de avaliação é o Apple M2 Max, com medições reais utilizando o perfil `bench` (otimizado para linkagem completa ativada). Todos os caminhos apresentaram fingerprint de resultado determinístico consistente.

- `record_hash`: 8,24 ns/op, vazão de 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, vazão de 210,72 M op/s
- `admit_hash`: 8,46 ns/op, vazão de 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, vazão de 324,28 M op/s
- Caminho vetorial de `reset`: 3310,53 ns/op
- Caminho escalar de `reset`: 3366,95 ns/op (melhora de aproximadamente 1,02×, limitado principalmente pela largura de banda de escrita de memória)
- Consumo de memória constante: 196608 B
