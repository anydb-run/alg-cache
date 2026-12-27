## Afköstmælingar

Mælingaumhverfi er Apple M2 Max, mælingar framkvæmdar með `bench`-stillingarskránni (bætur þegar fullt tengi er virkjað), allar leiðir staðfestar með ákveðnum niðurstöðufingraförum.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, flæði 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, flæði 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, flæði 404.99 M op/s
- `decay_all` vigurlína: 0.05 ns/slot, flæði 19786.60 M op/s
- `decay_all` skalarlína: 0.05 ns/slot, flæði 20125.91 M op/s (sjálfvirk vigrun þýðarans, báðar takmarkaðar af bandbreidd L1-minnissafns)
- Stöðug minnisnotkun: 34816 B
