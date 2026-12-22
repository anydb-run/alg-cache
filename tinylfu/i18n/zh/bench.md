## 性能评测

评测环境为 Apple M2 Max，使用 `bench` 配置文件（开启全量链接时优化）实测，所有路径均通过确定性结果校验指纹一致。

- `record_hash`：8.24 ns/op，吞吐 121.40 M op/s
- `estimate_hash`：4.75 ns/op，吞吐 210.72 M op/s
- `admit_hash`：8.46 ns/op，吞吐 118.20 M op/s
- `estimate_batch`：3.08 ns/op，吞吐 324.28 M op/s
- `reset` 向量路径：3310.53 ns/op
- `reset` 标量路径：3366.95 ns/op（提升约 1.02 倍，主要受限于内存写带宽）
- 恒定内存占用：196608 B
