## Soorituse hindamine

Hindamiskeskkonnaks on Apple M2 Max; mõõtmiste tegemiseks kasutati `bench` konfiguratsioonifaili (optimeeritud täieliku linkimise lubamisel) ning kõik teed on läbinud deterministlike tulemuste sõrmejälje kontrolli.

- `record_hash`: 8,24 ns/op, p99 9,58 ns, läbilaskevõime 121,35 M op/s
- `estimate_hash`: 4,70 ns/op, p99 4,77 ns, läbilaskevõime 212,62 M op/s
- `estimate_batch`: 2,47 ns/op, p99 2,60 ns, läbilaskevõime 404,99 M op/s
- `decay_all` vektorrada: 0,05 ns/slot, läbilaskevõime 19786,60 M op/s
- `decay_all` skalaarrada: 0,05 ns/slot, läbilaskevõime 20125,91 M op/s (kompilaator vektoriseerib automaatselt; mõlemad on piiratud L1 vahemälu läbilaskevõimega)
- Konstantne mälukasutus: 34816 B
