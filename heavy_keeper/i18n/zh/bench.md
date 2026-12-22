## 性能评测

评测环境为 Apple M2 Max，使用 `bench` 配置文件（开启全量链接时优化）实测，所有路径均通过确定性结果校验指纹一致。

- `record_hash`：8.24 ns/op，p99 9.58 ns，吞吐 121.35 M op/s
- `estimate_hash`：4.70 ns/op，p99 4.77 ns，吞吐 212.62 M op/s
- `estimate_batch`：2.47 ns/op，p99 2.60 ns，吞吐 404.99 M op/s
- `decay_all` 向量路径：0.05 ns/slot，吞吐 19786.60 M op/s
- `decay_all` 标量路径：0.05 ns/slot，吞吐 20125.91 M op/s（编译器自动向量化，两者均受限于一级缓存带宽）
- 恒定内存占用：34816 B
