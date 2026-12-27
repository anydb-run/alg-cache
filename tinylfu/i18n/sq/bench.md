## Vlerësimi i performancës

Mjedisi i vlerësimit është Apple M2 Max; testi u krye me skedarin e konfigurimit `bench` (optimizuar për lidhjen e plotë). Të gjitha rrugët kanë kaluar verifikimin e rezultateve deterministe me gishta identikë.

- `record_hash`: 8.24 ns/op, fluksi 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, fluksi 210.72 M op/s
- `admit_hash`: 8.46 ns/op, fluksi 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, fluksi 324.28 M op/s
- Rruga vektoriale e `reset`: 3310.53 ns/op
- Rruga skalarë e `reset`: 3366.95 ns/op (rritje rreth 1.02×, kryesisht e kufizuar nga gjerësia e brezit të shkrimit në memorie)
- Përdorim konstant i memories: 196608 B
