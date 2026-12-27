## Meascún Gnéamhsholúchta

Is é Apple M2 Max comhthéacs an mheascúin; deimhnítear torthaí praiticiúla ag baint úsáide as an gconfig `bench` (optimaithe le nascadh iomlán), agus tá cuilcphriontaí deimhinneacha comhréireach ar gach slí.

- `record_hash`: 8.24 ns/op, trácht 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, trácht 210.72 M op/s
- `admit_hash`: 8.46 ns/op, trácht 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, trácht 324.28 M op/s
- Slí veicteora `reset`: 3310.53 ns/op
- Slí scálach `reset`: 3366.95 ns/op (tógáil thart ar 1.02 oiread, srianta go príomha le headras scríbhneoireachta cuimhne)
- Úsáid cuimhne tairiseach: 196608 B
