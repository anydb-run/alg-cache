## Performance Evaluation

Evaluated on an Apple M2 Max using the `bench` profile (full link-time optimization enabled). All paths were verified to produce identical deterministic result fingerprints.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, throughput 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, throughput 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, throughput 404.99 M op/s
- `decay_all` vector path: 0.05 ns/slot, throughput 19786.60 M op/s
- `decay_all` scalar path: 0.05 ns/slot, throughput 20125.91 M op/s (auto-vectorized by the compiler; both are limited by L1 cache bandwidth)
- Constant memory usage: 34816 B
