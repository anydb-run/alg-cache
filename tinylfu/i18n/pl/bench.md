## Ocena wydajności

Środowisko testowe to Apple M2 Max; pomiar wykonano z plikiem konfiguracyjnym `bench` (z włączoną optymalizacją dla pełnego łączenia), a wszystkie ścieżki przeszły weryfikację deterministycznych wyników ze zgodnym współczynnikiem kontrolnym.

- `record_hash`: 8.24 ns/op, przepustowość 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, przepustowość 210.72 M op/s
- `admit_hash`: 8.46 ns/op, przepustowość 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, przepustowość 324.28 M op/s
- `reset` – ścieżka wektorowa: 3310.53 ns/op
- `reset` – ścieżka skalarna: 3366.95 ns/op (ok. 1.02× szybsza; główne ograniczenie to przepustowość zapisu do pamięci)
- Stałe zajęcie pamięci: 196608 B
