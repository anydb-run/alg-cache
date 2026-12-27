# wsieve

SIEVE エビクションアルゴリズム（NSDI 2024）に基づく、エントリ数と総ウェイトの二重制限を備えたコンパクトなキャッシュライブラリ。`no_std` と `alloc` をサポート。

内部では単一のスロット配列にキー・値・ウェイト・アクセスフラグ・キューリンクを格納し、[hashbrown](https://crates.io/crates/hashbrown) の `HashTable<u32>` と [ihash](https://crates.io/crates/ihash) の `IHasher` でスロットをインデックスする。各キーは 1 件のみ格納され、リードヒット時は `visited` をセットするのみでリストノードは移動しない。エビクションカーソル `hand` は最も古い端から最新端へ走査し、アクセス済みのエントリにセカンドチャンスを付与する。

## パフォーマンス評価

評価環境は Apple M2 Max。`bench` プロファイル（フルリンク時に最適化を有効）を使用し、Zipf 分布（キー空間が容量の 8 倍、操作数 20 万）のもとで、同一のベースハッシュテーブルを持つ doubly linked list LRU と比較する。

- 容量 4096、ウェイト上限 16384：
  - `wsieve`：11.84 ns/op（84.45 Mops/s）、ミス率 23.39%
  - LRU：11.84 ns/op（84.44 Mops/s）、ミス率 26.88%
  - 所要時間の比：1.00 倍、ミス率 3.49 ポイント低下
- 容量 16384、ウェイト上限 65536：
  - `wsieve`：11.68 ns/op（85.62 Mops/s）、ミス率 24.42%
  - LRU：12.36 ns/op（80.90 Mops/s）、ミス率 25.40%
  - 加速比：1.06 倍、ミス率 0.98 ポイント低下

## 特徴

- `len() <= max_entry()` と `weight() <= max_weight()` の二重不変条件を厳密に維持
- 構築時にゼロ制限値および `u32::MAX` を超えるエントリ上限を拒否。書き込み・更新時に `max_weight` を超えるウェイトを拒否し、失敗時は既存のキャッシュ状態を変更しない
- ヒットパスではリストの並び替えなし・追加ヒープアロケーションなし。借用キーによるクエリをサポート
- コールバック形式の書き込みインターフェース `insert_on_evict` を提供し、高頻度エビクションパスでの `Vec` アロケーションを回避
- ゼロウェイトのエントリをサポート（エントリ上限の制約は引き続き適用）
- 空闲スロットのリスト経由でメモリを再利用。`shrink_to_fit` により末尾の空スロットを回収しインデックスを圧縮可能
- 純粋に安全な Rust 実装、`unsafe` 不使用

## 使用例

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1 をアクセス済みとしてマーク。エビクションスキャン時にセカンドチャンスを確保する。
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // page:4 を挿入すると総ウェイトが上限超過（1200 > 1024）となり、未アクセスの page:2 がエビクションされる。
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // ウェイト上限超過の書き込みは拒否され、既存エントリは変更されない。
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## インターフェース

- `WSieve`：キャッシュ本体
  - 構築と状態：`try_new`、`max_entry`、`max_weight`、`len`、`is_empty`、`weight`
  - 照会：`get`、`get_mut`、`peek`、`contains`、`iter`
  - 書き込みと削除：`insert`、`insert_on_evict`、`remove`、`evict_one`、`trim_to_weight`、`trim_to_len`、`clear`、`shrink_to_fit`
- `InsertOut`：`insert` の戻り値、`replaced` と `evicted_li` を含む
- `Iter`：新しいものから古いものへの順に滞留エントリを走査するイテレータ、アクセスマークを変更しない
- `Error`：エラー列挙型（`ZeroLimit`、`WeightExceedsMax`、`WeightOverflow`、`CapacityOverflow`）、`Display` と `core::error::Error` を実装
