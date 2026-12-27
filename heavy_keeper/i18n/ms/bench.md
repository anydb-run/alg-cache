## Penilaian Prestasi

Persekitaran penilaian ialah Apple M2 Max, diuji menggunakan fail konfigurasi `bench` (pengoptimuman semasa pautan penuh diaktifkan), dan semua laluan telah disahkan melalui cap jari hasil deterministik yang konsisten.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, throughput 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, throughput 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, throughput 404.99 M op/s
- Laluan vektor `decay_all`: 0.05 ns/slot, throughput 19786.60 M op/s
- Laluan skalar `decay_all`: 0.05 ns/slot, throughput 20125.91 M op/s (penyusun melakukan pengvektoran secara automatik; kedua-duanya dihadkan oleh lebar jalur cache tahap pertama)
- Penggunaan memori tetap: 34816 B
