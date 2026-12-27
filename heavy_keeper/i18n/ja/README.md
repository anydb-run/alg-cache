# heavy_keeper

`no_std` 環境向けの常駐メモリホットキー・トラッカー。HeavyKeeper 指数減衰アルゴリズムを実装する。

固定サイズの SoA バケットテーブルでフィンガープリントとカウントを保存し、有界最小ヒープで Top-K を維持する。コールドキーの書き込みにおけるヒープアロケーションはゼロ。

[fearless_simd](https://crates.io/crates/fearless_simd) によるバッチ減衰・バッチ推定の高速化に対応し、ハッシュ計算には [ihash](https://crates.io/crates/ihash) を使用する。

${ ./bench.md }

## 機能

- メモリ使用量固定：バケットテーブルは `fp_li` と `count_li` を分離保存し、テーブル容量と Top-K スロット数は作成時に確定する
- 指数減衰：コンパイル時に固定小数ルックアップで減衰確率を算出。決定論的な `xorshift64*` 擬似乱数源を内蔵し、実行時に浮演算を使用しない
- コールドキー零アロケーション：キーが有界最小ヒープに入堆・置換される時のみ、キーバイトのコピーをアロケート
- 可移植なベクトル化：`fearless_simd` によるバッチ半減減衰とバッチ周波数推定を実行。`std` を無効化すると自動的にスカラー実装にフォールバック
- 非安全コードゼロ：純粋に安全な Rust で実装。境界外のパラメータは自動的にクランプされ、パニックは発生しない

## 使用例

```rust
use heavy_keeper::HeavyKeeper;

fn main() {
  let mut tracker = HeavyKeeper::with_k(3);

  for _ in 0..50 {
    tracker.record(b"hot:home");
  }
  for _ in 0..30 {
    tracker.record(b"hot:search");
  }
  for _ in 0..15 {
    tracker.record(b"hot:profile");
  }
  for i in 0..200u32 {
    let key = format!("cold:{i}");
    tracker.record(key.as_bytes());
  }

  // 固定テーブル容量、ヒープしきい値、単一キーの推定値を出力
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // 事前計算済みハッシュ一群をバッチ推定
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // カウント値の降順でホットキーを出力
  println!("top_li        : {:?}", tracker.top_li());

  // 全体を半減してクリアし再利用
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## インターフェース

- `HeavyKeeper::new(k, width, depth)`：指定した Top-K 上限・バケット幅・行数でトラッカーを作成。幅と行数は自動的にクランプされ、幅は 2 の幂に切り上げられる
- `HeavyKeeper::with_k(k)`：既定の L1 レジデント設定でトラッカーを作成
- `record(key)`：ハッシュを計算しキー出現を 1 回記録。現在の推定周波数を返す
- `record_with_hash(hash, key)`：事前計算済みハッシュでキー出現を記録。Top-K に該当し得る場合のみ最小ヒープにアクセス
- `record_hash(hash)`：バケットテーブルのカウントのみを更新し、Top-K ヒープにはアクセスしない
- `estimate(key)`：キーの現在の推定周波数を返す
- `estimate_hash(hash)`：事前計算済みハッシュで推定周波数を返す
- `estimate_batch(hash_li, out)`：ベクトル化で共通プレフィックス範囲内のハッシュ周波数をバッチ推定
- `decay_all()`：`fearless_simd` によりバケットカウントと Top-K カウントを全体右シフトして半減し、ゼロになったエントリを除去
- `decay_all_scalar()`：スカラー参照実装による全体半減。対照検証に使用
- `top_li()`：推定周波数の降順で並べたホットキーのスライスとカウントを返す
- `min_top_count()`：満杯状態の最小ヒープの最小カウントを返す。満杯でない場合や上限がゼロの場合はゼロを返す
- `clear()`：バケットテーブル、Top-K、乱数源の状態をクリア
- `memory_bytes()`：バケットテーブルと Top-K スロットの固定バイト容量を返す。保持済みホットキー的可変長バイト内容は含まれない
