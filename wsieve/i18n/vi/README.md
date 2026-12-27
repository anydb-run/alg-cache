# wsieve

Thư viện cache compact với giới hạn kép (số mục và tổng trọng lượng) dựa trên thuật toán đào thải SIEVE (NSDI 2024), hỗ trợ `no_std` và `alloc`.

Bên trong sử dụng mảng slot duy nhất để lưu trữ khóa, giá trị, trọng lượng, cờ truy cập và liên kết hàng đợi, kết hợp `HashTable<u32>` của [hashbrown](https://crates.io/crates/hashbrown) và `IHasher` của [ihash](https://crates.io/crates/ihash) để lập chỉ mục các slot. Mỗi khóa chỉ lưu một bản, khi đọc trúng chỉ đặt cờ `visited`, không di chuyển node danh sách liên kết; con trỏ đào thải `hand` quét từ đầu cũ nhất về đầu mới nhất, tạo cơ hội lần hai cho các mục đã được truy cập.

## Đánh hiệu năng

Môi trường đánh giá là Apple M2 Max, sử dụng profile `bench` (tối ưu khi bật link toàn bộ), so sánh LRU danh sách liên kết hai chiều dùng cùng bảng băm nền tảng, dưới phân phối Zipf (không gian khóa gấp 8 lần dung lượng, 200.000 thao tác).

- Dung lượng 4096, giới hạn trọng lượng 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), tỷ lệ trượt 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), tỷ lệ trượt 26.88%
  - Tỷ số thời gian: 1.00 lần, tỷ lệ trượt giảm 3.49 điểm phần trăm
- Dung lượng 16384, giới hạn trọng lượng 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), tỷ lệ trượt 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), tỷ lệ trượt 25.40%
  - Tỷ số tăng tốc: 1.06 lần, tỷ lệ trượt giảm 0.98 điểm phần trăm

## Tính năng

- Nghiêm ngặt duy trì bất biến kép `len() <= max_entry()` và `weight() <= max_weight()`
- Hàm khởi tạo từ chối giới hạn bằng 0 và số mục vượt `u32::MAX`; ghi hoặc cập nhật từ chối trọng lượng vượt `max_weight`, và khi thất bại không thay đổi trạng thái cache hiện có
- Lượt trúng không sắp xếp lại danh sách liên kết, không phân bổ thêm trên đống; hỗ trợ truy vấn bằng khóa mượn
- Cung cấp giao diện ghi callback `insert_on_evict`, tránh phân bổ `Vec` trên đường đào thải tần suất cao
- Hỗ trợ mục trọng lượng bằng 0, vẫn bị ràng buộc bởi giới hạn số mục
- Tái sử dụng bộ nhớ qua danh sách liên kết slot trống, `shrink_to_fit` thu hồi slot rỗng phía cuối và nén chỉ mục
- Thực hiện Rust an toàn hoàn toàn, không có `unsafe`

## Ví dụ sử dụng

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Đánh dấu page:1 đã được truy cập, khi quét đào thải sẽ giữ cơ hội lần hai cho nó.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Sau khi chèn page:4, tổng trọng lượng vượt giới hạn (1200 > 1024), đào thải page:2 chưa được truy cập.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Việc ghi vượt giới hạn trọng lượng sẽ bị từ chối và không thay đổi các mục hiện có.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Mô tả giao diện

- `WSieve`: thể cache chính
  - Khởi tạo và trạng thái: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Truy vấn: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Ghi và xóa: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: kết quả trả về của `insert`, bao gồm `replaced` và `evicted_li`
- `Iter`: bộ lặp du lịch các mục đang cư trú theo thứ tự từ mới đến cũ, không thay đổi cờ truy cập
- `Error`: liệt kê lỗi (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), triển khai `Display` và `core::error::Error`
