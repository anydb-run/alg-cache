## Pagtatasa ng Pagganap

Ang kapaligiran ng pagtatasa ay Apple M2 Max, gamit ang `bench` na file ng konfigurasyon (naka-optimize habang naka-enable ang full linking) na nasukat, at ang lahat ng daan ay nakapasa sa deteryministikong pagsukat ng resulta na may magkakapare-parehong fingerprint.

- `record_hash`: 8.24 ns/op, throughput 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, throughput 210.72 M op/s
- `admit_hash`: 8.46 ns/op, throughput 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, throughput 324.28 M op/s
- `reset` na daan ng vector: 3310.53 ns/op
- `reset` na daan ng scalar: 3366.95 ns/op (mga 1.02x na pagtaas, pangunahing limitado sa bandwidth ng pagsulat ng memory)
- Pantay na paggamit ng memoria: 196608 B
