# heavy_keeper

Trình theo dõi khóa nóng bộ nhớ thường trú cho môi trường `no_std`, triển khai thuật toán suy giảm mũ HeavyKeeper.

Dùng bảng bucket SoA kích thước cố định để lưu dấu vân tay và bộ đếm, kết hợp đống tối thiểu có giới hạn để duy trì Top-K, khóa lạnh ghi nhận không phân bổ đống.

Hỗ trợ tăng tốc suy giảm hàng loạt và ước tính hàng loạt qua [fearless_simd](https://crates.io/crates/fearless_simd), tính băm sử dụng [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Tính năng

- Dung lượng bộ nhớ cố định: bảng bucket lưu `fp_li` và `count_li` tách biệt, dung lượng bảng và số ô Top-K được xác định khi khởi tạo
- Suy giảm mũ: bảng tra cứu điểm cố định thời gian biên dịch tính xác suất suy giảm, nguồn giả ngẫu nhiên xác định `xorshift64*` tích hợp sẵn, không có phép toán số nổi khi chạy
- Khóa lạnh không phân bổ: chỉ phân bổ bản sao byte khóa khi khóa đi vào hoặc thay thế trong đống tối thiểu có giới hạn
- Vector hóa có thể di chuyển: thực hiện suy giảm chu kỳ bán rã hàng loạt và ước tính tần suất hàng loạt qua `fearless_simd`, tự động quay lại triển khai scalar khi tắt `std`
- Không có mã không an toàn: viết bằng Rust an toàn thuần túy, tham số vượt ranh giới ngoại lệ được kẹp tự động, không kích hoạt panic

## Demo sử dụng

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

  // In ra dung lượng bảng cố định, ngưỡng đống và giá trị ước tính cho một khóa
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Ước tính hàng loạt một nhóm băm đã tính trước
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // In ra khóa nóng theo thứ tự giảm trị bộ đếm
  println!("top_li        : {:?}", tracker.top_li());

  // Suy giảm chu kỳ bán rã toàn bộ và làm sạch để tái sử dụng
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Mô tả giao diện

- `HeavyKeeper::new(k, width, depth)`: khởi tạo trình theo dõi với giới hạn Top-K, độ rộng bucket và số dòng đã chỉ định; độ rộng và số dòng được kẹp tự động, độ rộng làm tròn lên lũy thừa hai
- `HeavyKeeper::with_k(k)`: khởi tạo trình theo dõi với cấu hình thường trú L1 mặc định
- `record(key)`: tính băm và ghi nhận một lần xuất hiện của khóa, trả về tần suất ước tính hiện tại
- `record_with_hash(hash, key)`: dùng băm đã tính trước để ghi nhận xuất hiện của khóa, chỉ truy cập đống tối thiểu khi có thể vào Top-K
- `record_hash(hash)`: chỉ cập nhật bộ đếm bảng bucket, không tác động đến đống Top-K
- `estimate(key)`: trả về tần suất ước tính hiện tại của khóa
- `estimate_hash(hash)`: trả về tần suất ước tính theo băm đã tính trước
- `estimate_batch(hash_li, out)`: ước tính hàng loạt bằng vector tần suất băm trong phạm vi tiền tố chung
- `decay_all()`: dùng `fearless_simd` dịch phải một bit toàn bộ bộ đếm bucket và bộ đếm Top-K, đồng thời loại bỏ các mục về không
- `decay_all_scalar()`: triển khai tham chiếu scalar của suy giảm chu kỳ bán rã toàn bộ, dùng để đối chiếu xác minh
- `top_li()`: trả về mảng khóa nóng và bộ đếm sắp xếp theo tần suất ước tính giảm dần
- `min_top_count()`: trả về bộ đếm nhỏ nhất của đống tối thiểu đã đầy, trả về không khi chưa đầy hoặc giới hạn bằng không
- `clear()`: xóa trống bảng bucket, Top-K và trạng thái nguồn ngẫu nhiên
- `memory_bytes()`: trả về dung lượng byte cố định của bảng bucket và các ô Top-K, không gồm nội dung byte độ dài biến đổi của các khóa nóng đã giữ
