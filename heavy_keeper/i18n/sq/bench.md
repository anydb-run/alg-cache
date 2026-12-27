## Vlerësimi i performancës

Mjedisi i vlerësimit është Apple M2 Max; i testuar me skedarin e konfigurimit `bench` (i optimizuar kur aktivizohet lidhja e plotë). Të gjitha rrugët kanë kaluar verifikimin e rezultatit determinist me fingerprint të njëjtë.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, prodhimtari 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, prodhimtari 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, prodhimtari 404.99 M op/s
- `decay_all` rruga vektoriale: 0.05 ns/slot, prodhimtari 19786.60 M op/s
- `decay_all` rruga skalar: 0.05 ns/slot, prodhimtari 20125.91 M op/s (kompilatori e vektorizon automatikisht; të dyja kufizohen nga banda e kujtesës së nivelit të parë)
- Përdorimi konstant i kujtesës: 34816 B
