## Penilaian Kinerja

Lingkungan pengujian menggunakan Apple M2 Max, dengan profil `bench` (pengoptimalan saat tautan penuh diaktifkan). Semua jalur diverifikasi melalui hasil deterministik untuk memastikan kecocokan sidik jari.

- `record_hash`: 8,24 ns/op, p99 9,58 ns, throughput 121,35 M op/s
- `estimate_hash`: 4,70 ns/op, p99 4,77 ns, throughput 212,62 M op/s
- `estimate_batch`: 2,47 ns/op, p99 2,60 ns, throughput 404,99 M op/s
- Jalur vektor `decay_all`: 0,05 ns/slot, throughput 19786,60 M op/s
- Jalur skalar `decay_all`: 0,05 ns/slot, throughput 20125,91 M op/s (dikompilasi otomatis menjadi vektor; keduanya dibatasi bandwidth cache L1)
- Penggunaan memori konstan: 34816 B
