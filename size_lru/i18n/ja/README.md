# size_lru

バイト単位の予算で可変長オブジェクトをキャッシュします。LHD は最近のアクセス間隔と過去のヒット状況に基づき、バイトあたりの期待ヒット回数が低いエントリを優先的に淘汰します。

オブジェクトストレージでは、メタデータやホットシャードのキャッシュに利用できます。キャッシュキーにはオブジェクトのバージョンとシャード位置を含め、上書き後に古い内容が読み込まれるのを防いでください。

## 使用例

完全な実行可能コードは [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs) を参照してください。

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // 淘汰直前に取り除かれる値を読み取れます
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("淘汰 key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // さらに1件書き込んで淘汰をトリガーします
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## サイズパラメータ

`set` の `size` は値自体が占めるバイト数を表します。キャッシュは各レコードに `ENTRY_OVERHEAD`（96バイト）の固定オーバーヘッドを自動で加算し、予算に計上します。

レコード1件がオーバーヘッドを含めて予算を超えた場合は書き込みられません。そのキーが既に存在する場合は、古いエントリを削除してコールバックがトリガーされます。

予算は項目の記帳合計額のみを制約します。コンテナの予約領域、統計テーブル、申告されていないヒープ割り当ては実際のメモリ使用量に影響します。大型オブジェクトをキャッシュする際は、シャーディング単位での課金により、`u32` の範囲を超える長さが切り詰められるのを防げます。

## 淘汰コールバック

`OnRm` は削除または淘汰の前にトリガーされます。`cache.peek(key)` を介して、削除予定の値を読み取れます。コールバックは読み取り専用のキャッシュ参照のみを受け取り、キャッシュ状態の変更はできません。収容可能な上書き書き込みはコールバックをトリガーしません。

コールバックが不要な場合は `Lhd::new(max)` を使用します。デフォルトのコールバック `NoOnRm` は追加の動作を発生しません。

## インターフェース

- `Lhd::new(max)`：指定のバイト予算でキャッシュを作成します。
- `Lhd::with_on_rm(max, on_rm)`：削除コールバック付きのキャッシュを作成します。
- `get(&mut self, key)`：値を読み取り、ヒット統計を更新します。
- `peek(&self, key)`：値を読み取りますが、ヒット統計は更新しません。
- `set(&mut self, key, val, size)`：項目を書き込みまたは更新し、予算超過時は淘汰します。
- `rm(&mut self, key)`：キーで項目を削除します。
- `size(&self)`、`max(&self)`、`set_max(&mut self, max)`、`len(&self)`、`is_empty(&self)`：バイト予算の参照または動的調整（縮小時は直ちに LHD により淘汰し `OnRm` をトリガー）、項目数と空かどうかの確認。
- `MemProbe`、`SysMemProbe`、`AdaptiveCfg`、`AdaptiveBudget`：クロスプラットフォームのアイドルメモリサンプリング（Linux では cgroup v2 と `/proc/meminfo` を総合的に利用、macOS では `host_statistics64` を読み取り）と、上下限クランプ・シャーディングによる均等分配・ヒステリシスデバウンスを備えた適応型容量調整コントローラー。
- `SizeLru`：汎用キャッシュインターフェース。`Lhd` と `NoCache` が両方とも実装済み。
- `NoCache`：何もしないキャッシュ。ジェネリックコードでキャッシュを無効にするか、ベースラインとして使用できます。
- `ENTRY_OVERHEAD`：1 レコードあたりの固定オーバーヘッド定数。

## 設計

- ホットメタデータとコールドペイロードを分離。サンプリング淘汰時は 1 件 16 バイトのメタデータ配列のみをスキャンし、キャッシュラインミスヒットを低減します。
- インデックスは 32 ビットハッシュと 32 ビットスロットを 1 つの `u64` にパックし、キーはペイロードにのみ保存することで重複クローンを防ぎます。線形探査と後方シフト削除を組み合わせることで、墓碑の蓄積を防止します。
- ペイロードはキーのハッシュ値を保持するため、淘汰や末尾項目の移動時にオブジェクトパスの再スキャンが不要です。
- コールドスタート時は読み取り専用の密度テーブルを共有。各年齢カテゴリは必要に応じてヒット・淘汰・密度配列を割り当てます。周期的減衰は有効化済みカテゴリのみを対象とします。
- 小さいキャッシュでは候補を全走査し、大きいキャッシュではランダムサンプリングを行い、最大 256 個のエントリを比較する。密度がゼロに到達すればそこで停止できる。既存エントリを拡張する際は、まず候補セットから外すことで即座に淘汰されるのを防ぐ。

## 複雑度

ハッシュ分布が均一でキー長が固定の場合、クエリと削除の期待時間は O(1) である。1回の書き込みで e 個のエントリを淘汰する場合、期待償却時間は O(1 + e) である。長いキーではハッシュ計算と比較のコストも加算し、コールバック、デストラクト、周期統計更新も 1 回あたりのレイテンシに影響する。

連続配列とインデックスの占用量は過去のエントリ数ピークに比例し、削除後も容量は保持される。各統計配列は 16 KiB を占有し、全て有効にするとインスタンスあたり合計 672 KiB となる。

サンプリングには [fastrand](https://crates.io/crates/fastrand) を、ハッシュ計算には [ihash](https://crates.io/crates/ihash) を使用する。

## 背景

1966 年、László Bélády が最適なキャッシュ淘汰戦略 MIN/OPT を提案した。将来最も遅くアクセスされるエントリを淘汰する方針であり、将来のリクエストを予知する必要があるため直接実装できない。

2018 年、Nathan Beckmann らが NSDI で [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) を発表し、キャッシュ淘汰を固定メモリ下でヒット数を最大化する最適化問題としてモデル化した。過去のアクセスから期待ヒット数を推定し、エントリサイズで除してヒット密度を算出、それに基づいて淘汰対象を選択する。
