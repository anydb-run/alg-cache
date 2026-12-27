## Tootsuse hindamine

Hindamiskeskkonnaks oli Apple M2 Max, kasutades `bench`-konfiguratsioonifaili (optimeeritud täieliku linkimise korral) tehtud praktilisi mõõtmisi; kõik teed kontrolliti deterministlike tulemuste sõrmejälje konsistentsuse põhjal.

- `record_hash`: 8.24 ns/op, läbilaskevõime 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, läbilaskevõime 210.72 M op/s
- `admit_hash`: 8.46 ns/op, läbilaskevõime 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, läbilaskevõime 324.28 M op/s
- `reset`-vektoritee: 3310.53 ns/op
- `reset`-skalaartee: 3366.95 ns/op (ligikaudu 1.02-kordne paranemine, peamiselt mälukirjutamise läbilaskevõimest tingitud piirangute tõttu)
- Konstantne mälukasutus: 196608 B
