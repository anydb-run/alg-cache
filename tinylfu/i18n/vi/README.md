# tinylfu

Bộ lọc tiếp cận tần suất TinyLFU có bộ nhớ cố định, dựa trên sơ đồ đếm tối thiểu, bộ lọc Bloom gác cổng và suy giảm cắt nửa định kỳ, chặn lưu lượng quét đơn lượt với chi phí bộ nhớ cực thấp, nâng cao tỷ lệ trúng bộ đệm.

Hỗ trợ chạy trong môi trường không có thư viện chuẩn, suy giảm cắt nửa và xóa bằng không được tăng tốc bằng chỉ lệnh vector của [fearless_simd](https://crates.io/crates/fearless_simd), hach khóa gốc do [ihash](https://crates.io/crates/ihash) cung cấp, toàn bộ không có mã không an toàn.

${ ./bench.md }

## Hướng dẫn sử dụng

```rust
use tinylfu::TinyLfu;

fn main() {
  // Khởi tạo bộ lọc với khoảng 1024 mục hoạt động.
  let mut filter = TinyLfu::new(1024);

  // Ghi nhận nhiều lần các khóa nóng, ghi nhận một lần các khóa nguội.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Truy vấn ước tính tần suất của một mục.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Chỉ cho tiếp cận khi tần suất ứng viên cao hơn nghiêm ngặt mục bị đào thải.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Ghi nhận hàng loạt và truy vấn hàng loạt các khóa đã băm trước.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Cắt nửa sơ đồ và làm trống bộ lọc gác cổng bằng chỉ lệnh vector.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Mô tả giao diện

- `TinyLfu::new`: tự động suy ra độ rộng sơ đồ, độ rộng bit gác cổng và ngưỡng cắt nửa theo quy mô khóa nóng dự kiến.
- `TinyLfu::with_params`: chỉ định rõ độ rộng sơ đồ, độ rộng bit gác cổng và ngưỡng suy giảm, tự động làm tròn lên thành lũy thừa của hai và xử lý an toàn các giá trị bằng không hoặc tham số cực nhỏ; khi độ rộng bit gác cổng bằng không thì bỏ qua lọc gác cổng, khi ngưỡng bằng không thì tắt cắt nửa tự động.
- `record_hash`, `record_key`: ghi nhận một lần truy cập và trả về ước tính tần suất hiện tại sau khi bão hòa.
- `record_batch`: ghi nhận hàng loạt các khóa đã băm trước, đi đường nhanh xen kẽ trong các khoảng chưa kích hoạt cửa sổ suy giảm.
- `estimate_hash`, `estimate_key`: truy vấn ước tính tần suất hiện tại của một mục.
- `estimate_batch`: truy vấn hàng loạt theo cách xen kẽ ước tính tần suất tiền tố chồng chéo của hai lát cắt.
- `admit_hash`, `admit_key`: trả về đúng khi tần suất ứng viên cao hơn nghiêm ngặt mục bị đào thải.
- `reset`: sử dụng chỉ lệnh vector để cắt nửa đồng nhất bộ đếm sơ đồ, xóa bằng không bộ lọc gác cổng và cắt nửa bộ đếm lấy mẫu.
- `clear`: xóa bằng không sơ đồ, bộ lọc gác cổng và bộ đếm lấy mẫu.
- `memory_bytes`: trả về số byte bộ nhớ đống do vùng đệm của sơ đồ và gác cổng sử dụng.

## Điểm thiết kế

- Đếm tần suất sử dụng bộ đếm bão hòa bốn bit, giới hạn trên cố định là mười lăm, ngăn các khóa nóng độc quyền lâu dài và duy trì mức dùng bộ nhớ cực nhỏ.
- Mỗi khối tám byte đóng gói bốn hàng bộ đếm, truy vấn và cập nhật một lần nằm trong cùng một dòng bộ đệm, đồng thời trình diện bên ngoài mảng byte liên tục để phối hợp cắt nửa vector.
- Bộ lọc gác cổng chặn các khóa xuất hiện lần đầu, ngăn dữ liệu quét một lần làm ô nhiễm sơ đồ chính, đồng thời xóa bằng không khi cắt nửa.
- Mặc định bật đặc tính `std` để tự động dò tìm tập chỉ lệnh vector, sau khi tắt đặc tính mặc định thì chuyển sang đường an toàn scalar thuần, tương thích hoàn toàn với môi trường không có thư viện chuẩn.
