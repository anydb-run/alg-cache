# s3fifo

A byte-weight-billed, scan-resistant S3-FIFO single-threaded in-memory cache.

Based on the S3-FIFO three-queue structure (the small queue absorbs one-off sequential scans, the main queue retains frequent hot entries, and the ghost queue records summaries of entries evicted from small to enable direct promotion on re-access), strictly maintaining total byte usage within the limit during writes and evictions. Internally, it uses a single hash index, intrusive doubly linked queues, and slot reuse to avoid key cloning and repeated hash computation on hot paths.

## Usage Example

```rust
use s3fifo::S3Fifo;

fn main() {
  // Create a cache with a 1000-byte limit (small queue about 100 bytes, main queue about 900 bytes).
  let mut cache = S3Fifo::new(1000);

  // Write hot entries and increase access frequency via get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek only reads the value and does not increase access frequency.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // A single sequential scan fills the small queue without evicting hot entries in main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Shrink the budget at runtime; excess entries are immediately evicted according to policy.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Actively delete entries and clear the cache.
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

## API

- `S3Fifo::new`: Create a cache instance with the specified maximum byte budget (minimum 1 byte).
- `max_byte` and `used_byte`: Query the current budget limit and used byte count.
- `len` and `is_empty`: Query the current live entry count and emptiness status.
- `set_max_byte`: Dynamically adjust the byte budget and immediately evict excess entries.
- `get` and `peek`: Read cache values; `get` increments the frequency count, while `peek` does not change the eviction state.
- `insert`: Write or overwrite an entry with an explicit `weight_byte`; if a single entry exceeds the limit, delete the old key and return `false`.
- `remove` and `clear`: Remove the specified key and release its byte count, or clear all entries and ghost records.

## Dependencies

- [ihash](https://crates.io/crates/ihash)
