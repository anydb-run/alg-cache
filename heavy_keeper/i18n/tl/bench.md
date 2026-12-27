## Pagsusuri sa Performance

Ang testing environment ay Apple M2 Max, nasukat gamit ang `bench` config file (naka-optimize sa full linking). Nakapasa ang lahat ng path sa deterministic result verification, consistent ang fingerprint.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, throughput 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, throughput 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, throughput 404.99 M op/s
- `decay_all` vector path: 0.05 ns/slot, throughput 19786.60 M op/s
- `decay_all` scalar path: 0.05 ns/slot, throughput 20125.91 M op/s (awtomatikong vectorization ng compiler, parehong limitado ng L1 cache bandwidth)
- Constanteng memory footprint: 34816 B
