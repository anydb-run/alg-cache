## Penilaian Prestasi

Persekitaran penilaian ialah Apple M2 Max, diukur secara langsung menggunakan fail konfigurasi `bench` (dioptimumkan semasa pautan penuh dikaktifkan), semua laluan telah lulus pengesahan cap jari hasil deterministik.

- `record_hash`: 8.24 ns/op, throughput 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, throughput 210.72 M op/s
- `admit_hash`: 8.46 ns/op, throughput 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, throughput 324.28 M op/s
- `reset` laluan vektor: 3310.53 ns/op
- `reset` laluan skalar: 3366.95 ns/op (peningkatan sekitar 1.02 kali, terhad terutamanya oleh lebar jalur tulis memori)
- Penggunaan memori tetap: 196608 B
