## Valutazione delle prestazioni

L'ambiente di valutazione è Apple M2 Max, con misurazioni effettuate tramite il file di configurazione `bench` (ottimizzazione con collegamento completo attivo); tutti i percorsi superano la validazione dei risultati deterministici con impronte digitali coerenti.

- `record_hash`: 8,24 ns/op, throughput 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, throughput 210,72 M op/s
- `admit_hash`: 8,46 ns/op, throughput 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, throughput 324,28 M op/s
- `reset` percorso vettoriale: 3310,53 ns/op
- `reset` percorso scalare: 3366,95 ns/op (miglioramento di circa 1,02×, limitato principalmente dalla banda di scrittura della memoria)
- Occupazione di memoria costante: 196608 B
