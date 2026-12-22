# size_lru

Đệm các đối tượng có độ dài thay đổi theo ngân sách byte. LHD ưu tiên loại bỏ các mục có số lần trúng dự kiến trên mỗi byte thấp hơn, dựa trên khoảng cách truy cập gần nhất và tình hình trúng theo lịch sử.

Lưu trữ đối tượng có thể dùng nó để đệm siêu dữ liệu hoặc các phân mảnh nóng. Khóa đệm nên bao gồm phiên bản đối tượng và vị trí phân mảnh, tránh đọc nội dung cũ sau khi ghi đè.

## Sử dụng

Mã nguồn đầy đủ có thể chạy được xem tại [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Có thể đọc giá trị sắp bị xóa trước khi loại bỏ
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Loại bỏ key={key} val={val}");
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

  // Ghi thêm một mục nữa để kích hoạt loại bỏ
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Tham số kích thước

`size` của `set` biểu thị số byte mà bản thân giá trị chiếm dụng. Bộ đệm tự động cộng thêm chi phí cố định `ENTRY_OVERHEAD` (96 byte) cho mỗi bản ghi và tính vào ngân sách.

Một bản ghi cùng với chi phí vượt quá ngân sách sẽ không được ghi vào. Nếu khóa đó đã tồn tại, mục cũ sẽ bị xóa và hàm gọi lại được kích hoạt.

Ngân sách chỉ giới hạn tổng số byte ghi nhận của các mục. Không gian dự phòng của container, bảng thống kê và các phân bổ heap chưa khai báo sẽ ảnh hưởng đến mức sử dụng bộ nhớ thực tế. Khi đệm các đối tượng lớn, có thể tính phí theo phân mảnh để tránh cắt ngắn độ dài vượt quá phạm vi `u32`.

## Hàm gọi lại khi loại bỏ

`OnRm` được kích hoạt trước khi xóa hoặc loại bỏ, có thể dùng `cache.peek(key)` để đọc giá trị sắp bị xóa. Hàm gọi lại chỉ nhận được tham chiếu bộ đệm chỉ đọc, không thể thay đổi trạng thái bộ đệm. Việc ghi đè có thể chứa được sẽ không kích hoạt hàm gọi lại.

Khi không cần hàm gọi lại, hãy dùng `Lhd::new(max)`, hàm gọi lại mặc định `NoOnRm` không thực hiện thêm hành động nào.

## Giao diện

- `Lhd::new(max)`: tạo bộ đệm với ngân sách byte được chỉ định.
- `Lhd::with_on_rm(max, on_rm)`: tạo bộ đệm có hàm gọi lại khi xóa.
- `get(&mut self, key)`: đọc giá trị và cập nhật thống kê truy cập trúng.
- `peek(&self, key)`: đọc giá trị mà không cập nhật thống kê truy cập trúng.
- `set(&mut self, key, val, size)`: ghi hoặc cập nhật mục, loại bỏ khi vượt quá ngân sách.
- `rm(&mut self, key)`: xóa theo khóa.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: xem hoặc điều chỉnh động ngân sách byte (khi thu hẹp dung lượng sẽ ngay lập tức loại bỏ theo LHD và kích hoạt `OnRm`), xem số lượng mục và liệu có trống hay không.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: lấy mẫu bộ nhớ trống đa nền tảng (Linux tổng hợp cgroup v2 và `/proc/meminfo`, macOS đọc `host_statistics64`) và bộ điều khiển điều chỉnh dung lượng thích ứng có kẹp giới hạn trên-dưới, phân chia đều theo phân mảnh và chống rung nhờ trễ.
- `SizeLru`: giao diện bộ đệm chung, cả `Lhd` và `NoCache` đều đã triển khai.
- `NoCache`: bộ đệm không thao tác, có thể dùng để tắt bộ đệm trong mã tổng quát hoặc làm đường cơ sở.
- `ENTRY_OVERHEAD`: hằng số chi phí cố định cho mỗi bản ghi.

## Thiết kế

- Tách biệt siêu dữ liệu nóng và dữ liệu tải lạnh. Khi lấy mẫu loại bỏ chỉ quét mảng siêu dữ liệu với mỗi mục 16 byte, giảm thiểu lỗi dòng bộ đệm.
- Chỉ mục đóng gói băm 32 bit và vị trí 32 bit vào một `u64`, khóa chỉ được lưu trong dữ liệu tải, tránh sao chép lặp lại. Thăm dò tuyến tính kết hợp với xóa dịch chuyển về sau, không tích tụ bia mộ.
- Dữ liệu tải lưu giá trị băm của khóa, khi loại bỏ và di chuyển mục cuối không cần quét lại đường dẫn đối tượng.
- Khởi động lạnh dùng chung bảng mật độ chỉ đọc. Mỗi nhóm tuổi được cấp phát mảng trúng, loại bỏ và mật độ theo nhu cầu. Suy giảm định kỳ chỉ xử lý các nhóm đã được kích hoạt.
- Bộ đệm nhỏ duyệt qua các ứng cử viên, bộ đệm lớn lấy mẫu ngẫu nhiên, so sánh tối đa 256 mục. Gặp mật độ bằng không là có thể dừng. Khi mở rộng một mục hiện có, trước tiên đưa nó ra khỏi tập ứng cử viên để tránh bị loại bỏ ngay lập tức.

## Độ phức tạp

Khi phân bố băm đồng đều và độ dài khóa cố định, thời gian kỳ vọng cho truy vấn và xóa là O(1). Một lần ghi loại bỏ e mục, thời gian amortized kỳ vọng là O(1 + e). Khóa dài còn phải tính thêm chi phí băm và so sánh, hàm gọi lại, hủy cấu trúc và cập nhật thống kê định kỳ cũng ảnh hưởng đến độ trễ của từng lần.

Mảng và chỉ mục liên tục chiếm dụng tỷ lệ thuận với số mục đỉnh trong lịch sử, dung lượng được giữ lại sau khi xóa. Mỗi mảng thống kê chiếm 16 KiB, khi tất cả được kích hoạt mỗi thực thể chiếm tổng cộng 672 KiB.

Phụ thuộc vào [fastrand](https://crates.io/crates/fastrand) để lấy mẫu và [ihash](https://crates.io/crates/ihash) để tính băm.

## Bối cảnh

Năm 1966, László Bélády đề xuất chiến lược loại bỏ bộ đệm tối ưu MIN/OPT: loại bỏ mục được truy cập muộn nhất trong tương lai. Chiến lược này cần biết trước các yêu cầu trong tương lai nên không thể triển khai trực tiếp.

Năm 2018, Nathan Beckmann và cộng sự đã công bố tại NSDI bài báo [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), mô hình hóa việc loại bỏ bộ đệm thành bài toán tối ưu hóa nhằm tối đa hóa số lần trúng với bộ nhớ cố định, dùng lịch sử truy cập để ước tính số lần trúng kỳ vọng, rồi chia cho kích thước mục để có mật độ trúng, từ đó chọn đối tượng cần loại bỏ.
