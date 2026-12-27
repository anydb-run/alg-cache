## Tathmini ya utendaji

Mazingira ya tathmini ni Apple M2 Max, kwa kutumia faili ya usanidi `bench` (kiungo kamili kimefunguliwa kwa uendeshaji bora), vipimo halisi vimefanywa; njia zote zimepitishwa kwa alama zinazolingana za uthibitishaji wa matokeo yasiyobadilika.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, mtiririko 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, mtiririko 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, mtiririko 404.99 M op/s
- Njia ya vekta ya `decay_all`: 0.05 ns/slot, mtiririko 19786.60 M op/s
- Njia ya skala ya `decay_all`: 0.05 ns/slot, mtiririko 20125.91 M op/s (kikompailia hufanya ugeuzi wa vekta kwa utaratibu; zote mbili zimekabiliwa na kikomo cha upakaji wa kachia ya kiwango cha kwanza)
- Matumizi ya kumbukumbu yasiyobadilika: 34816 B
