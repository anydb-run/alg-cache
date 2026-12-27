## Afköstmatsmát

Mæliumhverfið er Apple M2 Max, mælt með `bench`-stillingarskránni (optímið þegar fullt tenging er kveikt). Allar leiðir hafa verið staðfærðar með sömu ákveðnum niðurstöðufingraförum.

- `record_hash`: 8.24 ns/op, afköst 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, afköst 210.72 M op/s
- `admit_hash`: 8.46 ns/op, afköst 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, afköst 324.28 M op/s
- `reset` vektorleið: 3310.53 ns/op
- `reset` skalarleið: 3366.95 ns/op (bata um u.þ.b. 1,02 sinnum, aðallega takmarkað af minnisskrifbandbreidd)
- Fast minnisnotkun: 196608 B
