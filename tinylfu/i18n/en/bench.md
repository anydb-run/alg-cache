## Performance Evaluation

The evaluation environment is Apple M2 Max, measured using the `bench` configuration file (with full link-time optimization enabled); all paths passed deterministic result verification with matching fingerprints.

- `record_hash`: 8.24 ns/op, throughput 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, throughput 210.72 M op/s
- `admit_hash`: 8.46 ns/op, throughput 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, throughput 324.28 M op/s
- `reset` vector path: 3310.53 ns/op
- `reset` scalar path: 3366.95 ns/op (about 1.02x improvement, mainly limited by memory write bandwidth)
- Constant memory usage: 196608 B
