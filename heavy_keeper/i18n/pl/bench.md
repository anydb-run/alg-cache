## Testy wydajności

Środowisko testowe: Apple M2 Max. Testy wykonano z profilem `bench` (optymalizacja przy włączonym pełnym linkowaniu); wszystkie ścieżki przeszły weryfikację spójności sygnatury wyników deterministycznych.

- `record_hash`: 8,24 ns/op, p99 9,58 ns, przepustowość 121,35 M op/s
- `estimate_hash`: 4,70 ns/op, p99 4,77 ns, przepustowość 212,62 M op/s
- `estimate_batch`: 2,47 ns/op, p99 2,60 ns, przepustowość 404,99 M op/s
- Ścieżka wektorowa `decay_all`: 0,05 ns/slot, przepustowość 19786,60 M op/s
- Ścieżka skalarna `decay_all`: 0,05 ns/slot, przepustowość 20125,91 M op/s (kompilator automatycznie wektoryzuje; obie ścieżki są ograniczone przepustowością pamięci podręcznej L1)
- Stałe zużycie pamięci: 34816 B
