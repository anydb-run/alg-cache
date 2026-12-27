## パフォーマンス評価

評価環境は Apple M2 Max、`bench` 設定ファイル（フルリンク有効時の最適化）で測定。全パスとも決定論的結果の指紋照合に合格。

- `record_hash`：8.24 ns/op、p99 9.58 ns、スループット 121.35 M op/s
- `estimate_hash`：4.70 ns/op、p99 4.77 ns、スループット 212.62 M op/s
- `estimate_batch`：2.47 ns/op、p99 2.60 ns、スループット 404.99 M op/s
- `decay_all` ベクトルパス：0.05 ns/slot、スループット 19786.60 M op/s
- `decay_all` スカラーパス：0.05 ns/slot、スループット 20125.91 M op/s（コンパイラによる自動ベクトル化、両者ともL1キャッシュ帯域幅がボトルネック）
- 一定メモリ使用量：34816 B
