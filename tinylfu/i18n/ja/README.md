# tinylfu

固定メモリ消費の TinyLFU 頻度ベースアドミッションフィルタ。Count-Min Sketch、Gatekeeper Bloom Filter、周期的ハーフ減衰を基盤とし、極めて低いメモリコストで単一パススキャントラフィックを遮断してキャッシュヒット率を向上させる。

ノースタンダードライブラリ環境での動作に対応。ハーフ減衰とゼロクリアは [fearless_simd](https://crates.io/crates/fearless_simd) のベクトル命令で加速し、生キーハッシュは [ihash](https://crates.io/crates/ihash) が提供する。全工程で unsafe コードを一切使用しない。

${ ./bench.md }

## 使用例

```rust
use tinylfu::TinyLfu;

fn main() {
  // 約 1024 個のアクティブ項目でフィルタを初期化。
  let mut filter = TinyLfu::new(1024);

  // ホットキーを複数回記録し、コールドキーは 1 回のみ記録。
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // 単一项の頻度推定値を照会。
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // 候補頻度が退避項目より厳密に高い場合のみアドミット。
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // 事前ハッシュ済みキーのバッチ記録とバッチ照会。
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // ベクトル命令で Sketch をハーフ減衰し、Gatekeeper フィルタをクリア。
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## インターフェース説明

- `TinyLfu::new`：予想ホットキー規模に基づき Sketch 幅、Gatekeeper ビット幅、ハーフ減衰閾値を自動推導。
- `TinyLfu::with_params`：Sketch 幅、Gatekeeper ビット幅、減衰閾値を明示的に指定。自動的に 2 の累乗に切り上げ、ゼロまたは極小パラメータも安全に処理。Gatekeeper ビット幅がゼロの場合は Gatekeeper フィルタリングをスキップし、閾値がゼロの場合は自動ハーフ減衰を無効化。
- `record_hash`、`record_key`：単一アクセスを記録し、飽和後の現在の頻度推定値を返す。
- `record_batch`：事前ハッシュ済みキーをバッチ記録し、減衰ウィンドウ未トリガー区間ではインタリーブイッド fast path を採用。
- `estimate_hash`、`estimate_key`：単一项の現在の頻度推定値を照会。
- `estimate_batch`：2 つのスライスの重複プレフィックスの頻度推定を、インタリーブイッド方式でバッチ照会。
- `admit_hash`、`admit_key`：候補頻度が退避項目より厳密に高い場合に true を返す。
- `reset`：ベクトル命令で Sketch カウンタを一括ハーフ減衰し、Gatekeeper フィルタをゼロクリア、サンプリングカウントをハーフ減衰。
- `clear`：Sketch、Gatekeeper フィルタ、サンプリングカウントをすべてゼロクリア。
- `memory_bytes`：Sketch と Gatekeeper バッファのヒープメモリ消費バイト数を返す。

## 設計上の要点

- 頻度カウントは 4 ビット飽和カウンタを採用し上限を 15 に固定。ホットキーの長期独占を防ぎ、極めて小さなメモリ占用を維持する。
- 各 8 バイトブロック内に 4 行のカウンタをパッキングし、単一の照会と更新が同一キャッシュライン内に収まる。同時に外部からは連続バイト配列として露出し、ベクトルハーフ減衰と組み合わせる。
- Gatekeeper フィルタは初回出現キーを遮断し、ワンタイムスキャンデータがメイン Sketch を汚染するのを防ぐ。ハーフ減衰時に同期してゼロクリアする。
- デフォルトで `std` フィーチャを有効にし、ベクトル命令セットを動的に探測する。デフォルトフィーチャを無効化すると純粋な安全スカラーパスにフォールバックし、ノースタンダードライブラリ環境を完全サポート。
