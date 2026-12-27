## Deuchainn coileanaidh

Chaidh an deuchainn a dhèanamh air Apple M2 Max, a' cleachdadh faidhle-rèiteachaidh `bench` (le ceangal làn airson leasachaidh). Chaidh a h-uile slighe a dhearbhadh le fingerprintan dearbhaidh toraidhean cinnteach a bha co-ionann.

- `record_hash`: 8.24 ns/op, reata 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, reata 210.72 M op/s
- `admit_hash`: 8.46 ns/op, reata 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, reata 324.28 M op/s
- Slighe vectar `reset`: 3310.53 ns/op
- Slighe scalar `reset`: 3366.95 ns/op (àrdachadh mu 1.02 uair, air a bhacadh sa mhòr-chuid le leud-banna sgrìobhaidh cuimhne)
- Cleachdadh cuimhne cunbhalach: 196608 B
