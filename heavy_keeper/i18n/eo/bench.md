## Rendimentmezurado

La mezurmedio estas Apple M2 Max, mezurite per la `bench`-agordfajlo (optimumigita kun plena ligado ŝaltita); ĉiuj vojoj kongruis la fingropriton laŭ la determinismaj rezultoj.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, trafluo 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, trafluo 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, trafluo 404.99 M op/s
- `decay_all` vektora vojo: 0.05 ns/slot, trafluo 19786.60 M op/s
- `decay_all` skala vojo: 0.05 ns/slot, trafluo 20125.91 M op/s (la kompiler aŭtomate vektorigas; ambaŭ limigitaj de la trapaseblo de la L1-kachmemoro)
- Konstanta memorokupo: 34816 B
