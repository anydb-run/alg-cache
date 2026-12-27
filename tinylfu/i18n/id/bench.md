## Evaluasi Kinerja

Lingkungan pengujian adalah Apple M2 Max, diukur secara nyata menggunakan konfigurasi `bench` (dioptimalkan saat linking penuh diaktifkan), semua jalur telah melewati verifikasi fingerprint hasil deterministik yang konsisten.

- `record_hash`: 8.24 ns/op, throughput 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, throughput 210.72 M op/s
- `admit_hash`: 8.46 ns/op, throughput 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, throughput 324.28 M op/s
- `reset` jalur vektor: 3310.53 ns/op
- `reset` jalur skalar: 3366.95 ns/op (peningkatan sekitar 1.02 kali, terutama dibatasi bandwidth tulis memori)
- Penggunaan memori konstan: 196608 B
