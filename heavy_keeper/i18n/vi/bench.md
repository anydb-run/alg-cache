## Đánh giá hiệu năng

Môi trường đánh giá là Apple M2 Max, sử dụng tệp cấu hình `bench` (tối ưu khi bật liên kết toàn phần) để đo thực tế, tất cả các đường dẫn đều thông qua kiểm tra kết quả xác định và chữ ký nhất quán.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, thông lượng 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, thông lượng 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, thông lượng 404.99 M op/s
- `decay_all` đường dẫn vector: 0.05 ns/slot, thông lượng 19786.60 M op/s
- `decay_all` đường dẫn vô hướng: 0.05 ns/slot, thông lượng 20125.91 M op/s (trình biên dịch tự động vector hóa, cả hai đều bị giới hạn bởi băng thông cache mức 1)
- Độ chiếm dụng bộ nhớ không đổi: 34816 B
