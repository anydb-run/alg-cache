## Đánh giá hiệu năng

Môi trường đánh giá là Apple M2 Max, đo thực tế bằng file cấu hình `bench` (tối ưu khi bật liên kết đầy đủ), tất cả các đường dẫn đều có dấu vết xác thực kết quả tất định nhất quán.

- `record_hash`:8.24 ns/op, thông lượng 121.40 M op/s
- `estimate_hash`:4.75 ns/op, thông lượng 210.72 M op/s
- `admit_hash`:8.46 ns/op, thông lượng 118.20 M op/s
- `estimate_batch`:3.08 ns/op, thông lượng 324.28 M op/s
- `reset` đường vector:3310.53 ns/op
- `reset` đường vô hướng:3366.95 ns/op (cải thiện khoảng 1.02 lần, chủ yếu bị giới hạn bởi băng thông ghi bộ nhớ)
- Chiếm dụng bộ nhớ cố định:196608 B
