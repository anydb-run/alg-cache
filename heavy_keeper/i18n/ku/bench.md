## Nirxandina Performansê

Dorhûla pîvanê Apple M2 Max e; bi pirtûka mîhengê `bench` (optimîzekirin dema girêdana tevahî çalak be) ceribandinên rastîn hatin kirin, û hemû rêçan bi piştrastkirina wekhahatiya fingerprint-a encamên diyarker derbas bûn.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, berhemdarî 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, berhemdarî 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, berhemdarî 404.99 M op/s
- Rêça vektorî ya `decay_all`: 0.05 ns/slot, berhemdarî 19786.60 M op/s
- Rêça skaler a `decay_all`: 0.05 ns/slot, berhemdarî 20125.91 M op/s (kompîlator bixweber vektorî dike; her du jî ji bantena cache-a L1 sînordar in)
- Belengaza bîra sabît: 34816 B
