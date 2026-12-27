## Errendimendu-ebaluazioa

Ebaluazio-ingurunea Apple M2 Max bat da; `bench` konfigurazio-fitxategia erabiliz (estekak guztiz aktibatzean optimizatuta) egindako proba errealak dira, eta bide guztiek emaitza deterministen egiaztapen-hatz-marka berbera dute.

- `record_hash`: 8.24 ns/op, 121.40 M op/s-ko zama-ahalmena
- `estimate_hash`: 4.75 ns/op, 210.72 M op/s-ko zama-ahalmena
- `admit_hash`: 8.46 ns/op, 118.20 M op/s-ko zama-ahalmena
- `estimate_batch`: 3.08 ns/op, 324.28 M op/s-ko zama-ahalmena
- `reset` bide bektoriala: 3310.53 ns/op
- `reset` bide eskalarra: 3366.95 ns/op (1.02 aldiz hobekuntza ingurukoa, batez ere memoriaren idazteko bandazabalaren muga dela eta)
- Memoria-erabilera konstantea: 196608 B
