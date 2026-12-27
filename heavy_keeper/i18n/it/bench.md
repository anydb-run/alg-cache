## Valutazione delle prestazioni

L'ambiente di valutazione è un Apple M2 Max, con test effettivi eseguiti tramite il file di configurazione `bench` (ottimizzazione abilitata per il linking completo); tutti i percorsi hanno superato la verifica della coerenza del fingerprint tramite risultati deterministici.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, throughput 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, throughput 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, throughput 404.99 M op/s
- Percorso vettoriale di `decay_all`: 0.05 ns/slot, throughput 19786.60 M op/s
- Percorso scalare di `decay_all`: 0.05 ns/slot, throughput 20125.91 M op/s (vettorizzazione automatica del compilatore; entrambi i percorsi sono limitati dalla larghezza di banda della cache di primo livello)
- Occupazione di memoria costante: 34816 B
