# s3fifo

バイト単位の重み付けで課金されるスキャン汚染耐性を持つ S3-FIFO のシングルスレッドメモリキャッシュ。

S3-FIFO の3キュー構造（small キューは一度限りのシーケンシャルスキャンを吸収し、main キューは高頻度のホットエントリを保持し、ghost キューは small から追放されたエントリのサマリーを記録して再アクセス時の直接昇格を実現する）に基づき、書き込み時と追放時に合計バイト使用量を厳格に上限内に維持します。内部では単一ハッシュインデックス、侵入型双方向キュー、スロットの再利用を採用し、ホットパス上でのキーのクローンと重複したハッシュ計算を回避します。

## 使用例

```rust
use s3fifo::S3Fifo;

fn main() {
  // 上限1000バイトのキャッシュを作成します（small キューは約100バイト、main キューは約900バイト）。
  let mut cache = S3Fifo::new(1000);

  // ホットエントリを書き込み、get でアクセス頻度を上げます。
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek は値を読み取るだけで、アクセス頻度は増加しません。
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // 一度のシーケンシャルスキャンで small キューを埋めても、main 内のホットエントリは追放されません。
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // 実行時に予算を縮小すると、超過分は直ちにポリシーに従って追放されます。
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // エントリを手動で削除し、キャッシュをクリアします。
  let removed = cache.remove(&3);
  println!("removed key 3: {removed:?}");
  cache.clear();
  println!(
    "after clear -> empty: {}, used_byte: {}",
    cache.is_empty(),
    cache.used_byte()
  );
}
```

## インターフェース説明

- `S3Fifo::new`：指定された最大バイト予算を持つキャッシュインスタンスを作成します（下限は1バイト）。
- `max_byte` と `used_byte`：現在の予算上限と使用済みバイト数を照会します。
- `len` と `is_empty`：現在生存しているエントリ数と空かどうかの状態を照会します。
- `set_max_byte`：バイト予算を動的に調整し、超過するエントリを直ちに追放します。
- `get` と `peek`：キャッシュの値を読み取ります。`get` はアクセス頻度カウンターを増加させ、`peek` は追放状態を変更しません。
- `insert`：明示的な `weight_byte` に従ってエントリを書き込むか上書きします。単一エントリが上限を超える場合は古いキーを削除し、`false` を返します。
- `remove` と `clear`：指定されたキーを削除してバイト数を解放するか、すべてのエントリと ghost レコードをクリアします。

## 依存関係

- [ihash](https://crates.io/crates/ihash)
