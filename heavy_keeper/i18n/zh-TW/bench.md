## 效能評測

評測環境為 Apple M2 Max，使用 `bench` 設定檔（開啟全量連結時最佳化）實測，所有路徑均透過確定性結果校驗指紋一致。

- `record_hash`：8.24 ns/op，p99 9.58 ns，吞吐量 121.35 M op/s
- `estimate_hash`：4.70 ns/op，p99 4.77 ns，吞吐量 212.62 M op/s
- `estimate_batch`：2.47 ns/op，p99 2.60 ns，吞吐量 404.99 M op/s
- `decay_all` 向量路徑：0.05 ns/slot，吞吐量 19786.60 M op/s
- `decay_all` 標量路徑：0.05 ns/slot，吞吐量 20125.91 M op/s（編譯器自動向量化，兩者均受一級快取頻寬限制）
- 恆定記憶體佔用：34816 B
