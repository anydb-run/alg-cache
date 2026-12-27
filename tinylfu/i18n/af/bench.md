## Prestasie-evaluasie

Die toetseomgewende is Apple M2 Max, met die `bench` konfigurasiebestand (geoptimeer vir volledige skakel) in werklike toetse; alle paaie het 'n ooreenstemmende deterministiese verifikasievingserafdruk.

- `record_hash`: 8.24 ns/op, deurset 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, deurset 210.72 M op/s
- `admit_hash`: 8.46 ns/op, deurset 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, deurset 324.28 M op/s
- `reset` vektorpad: 3310.53 ns/op
- `reset` skaarpad: 3366.95 ns/op (ongeveer 1.02× beter, hoofsaaklik beperk deur geheuen-skryfbandbreedte)
- Konstante geheuengebruik: 196608 B
