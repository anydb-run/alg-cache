## 效能評測

評測環境為 Apple M2 Max，使用 `bench` 設定檔（開啟全量連結時最佳化）實測，所有路徑均透過確定性結果校驗指紋一致。

- `record_hash`：8.24 ns/op，吞吐量 121.40 M op/s
- `estimate_hash`：4.75 ns/op，吞吐量 210.72 M op/s
- `admit_hash`：8.46 ns/op，吞吐量 118.20 M op/s
- `estimate_batch`：3.08 ns/op，吞吐量 324.28 M op/s
- `reset` 向量路徑：3310.53 ns/op
- `reset` 標量路徑：3366.95 ns/op（提升約 1.02 倍，主要受限於記憶體寫入頻寬）
- 恆定記憶體佔用：196608 B
