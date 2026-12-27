## Measadh coileanaidh

B' e Apple M2 Max an àrainneachd deuchainn, air a thomhas le sgrìobhainn-rèiteachaidh `bench` (le optimization ceangal làn-ùine air a chur air), agus tha a h-uile slighe air a dhearbhadh le fingerprint dearbhaidh toraidh cinnteach co-ionann.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, trochur 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, trochur 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, trochur 404.99 M op/s
- `decay_all` slighe vectar: 0.05 ns/slot, trochur 19786.60 M op/s
- `decay_all` slighe sgàlar: 0.05 ns/slot, trochur 20125.91 M op/s (vectorachadh fèin-obrachail leis a' choimealaiche; tha an dà chuid air an cuingealachadh le leud-banna brisidh L1)
- Caitheamh cuimhne seasmhach: 34816 B
