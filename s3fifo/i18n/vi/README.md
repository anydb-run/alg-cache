# s3fifo

Bộ đệm nhớ đơn luồng S3-FIFO chống quét, tính phí theo trọng số byte.

Dựa trên cấu trúc ba hàng đợi của S3-FIFO (hàng đợi small hấp thụ các lượt quét tuần tự một lần, hàng đợi main giữ lại các mục hot có tần suất cao, hàng đợi ghost ghi lại bản tóm tắt của các mục bị đẩy ra khỏi small để thực hiện thăng cấp trực tiếp khi truy cập lại), hệ thống duy trì nghiêm ngặt tổng dung lượng byte không vượt quá giới hạn khi ghi và đẩy mục ra ngoài. Bên trong sử dụng chỉ mục băm đơn lần, hàng đợi hai chiều xâm nhập và tái sử dụng slot, tránh việc nhân bản khóa và tính toán băm lặp lại trên các đường dẫn hot.

## Ví dụ sử dụng

```rust
use s3fifo::S3Fifo;

fn main() {
  // Tạo bộ đệm với giới hạn tối đa 1000 byte (hàng đợi small khoảng 100 byte, hàng đợi main khoảng 900 byte).
  let mut cache = S3Fifo::new(1000);

  // Ghi các mục hot và tăng tần suất truy cập thông qua get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek chỉ đọc giá trị, không làm tăng tần suất truy cập.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Một lượt quét tuần tự duy nhất sẽ lấp đầy hàng đợi small mà không đẩy các mục hot trong main ra ngoài.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Thu hẹp ngân sách khi đang chạy, phần vượt quá sẽ bị đẩy ra ngay lập tức theo chính sách.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Xóa chủ động các mục và làm trống bộ đệm.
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

## Mô tả giao diện

- `S3Fifo::new`: Tạo một thực thể bộ đệm với ngân sách byte tối đa được chỉ định (ngưỡng dưới là 1 byte).
- `max_byte` và `used_byte`: Truy vấn giới hạn ngân sách hiện tại và số byte đã sử dụng.
- `len` và `is_empty`: Truy vấn số mục còn sống hiện tại và trạng thái trống.
- `set_max_byte`: Điều chỉnh động ngân sách byte và đẩy ngay lập tức các mục vượt quá.
- `get` và `peek`: Đọc giá trị trong bộ đệm; `get` sẽ tăng bộ đếm tần suất, `peek` không thay đổi trạng thái đẩy ra.
- `insert`: Ghi hoặc ghi đè mục theo `weight_byte` hiển thị; nếu một mục vượt quá giới hạn, khóa cũ sẽ bị xóa và trả về `false`.
- `remove` và `clear`: Xóa khóa được chỉ định và giải phóng số byte, hoặc làm trống tất cả các mục và bản ghi ghost.

## Phụ thuộc

- [ihash](https://crates.io/crates/ihash)
