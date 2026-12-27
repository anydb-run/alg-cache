## Suorituskyvyn vertailu

Testiympäristönä on Apple M2 Max, mitatut arvot saatiin käyttäen `bench`-asetustiedostoa (optimoitu täydellisen linkityksen ollessa käytössä), ja kaikkien reittien deterministinen tulosvalidointi varmistaa sormenjälkien vastaavuuden.

- `record_hash`: 8,24 ns/op, läpimeno 121,40 M op/s
- `estimate_hash`: 4,75 ns/op, läpimeno 210,72 M op/s
- `admit_hash`: 8,46 ns/op, läpimeno 118,20 M op/s
- `estimate_batch`: 3,08 ns/op, läpimeno 324,28 M op/s
- `reset`-vektorireitti: 3310,53 ns/op
- `reset`-skalaarireitti: 3366,95 ns/op (noin 1,02-kertain nopeampi, pääasiassa muistinkirjoituksen kaistan rajoittama)
- Vakio muistinjalkapaino: 196608 B
