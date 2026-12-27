## Prestasietoetsing

Die toetsomgewing is 'n Apple M2 Max; werklike metings is met die `bench`-konfigurasie (geoptimaliseer vir volledige skakeling) gedoen; alle paaie toon ooreenstemmende vingerafdrukke by deterministiese resultaatverifikasie.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, deurspoed 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, deurspoed 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, deurspoed 404.99 M op/s
- `decay_all`-vektorpad: 0.05 ns/slot, deurspoed 19786.60 M op/s
- `decay_all`-skalêrpad: 0.05 ns/slot, deurspoed 20125.91 M op/s (die kompilator voer outomatiese vektorisering uit; albei paaie word deur die vlak-1-kasbandwydte beperk)
- Konstante geheuegebruik: 34816 B
