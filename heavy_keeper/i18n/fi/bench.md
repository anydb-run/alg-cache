## Suorituskykyarvio

Arviointi suoritettiin Apple M2 Max -ympäristössä `bench`-määritystiedostolla (optimoitu täydellisellä linkkauksella); kaikki polut läpäisty deterministisen tulostunnisteen yhdenmukaisuustarkistus.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, läpäisykyky 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, läpäisykyky 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, läpäisykyky 404.99 M op/s
- `decay_all` vektoripolku: 0.05 ns/slot, läpäisykyky 19786.60 M op/s
- `decay_all` skaalapolku: 0.05 ns/slot, läpäisykyky 20125.91 M op/s (kääntäjä vektoroi automaattisesti; molemmat rajoittuvat L1-välimuistin kaistanleveyteen)
- Kiinteä muistinkäyttö: 34816 B
