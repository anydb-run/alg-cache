## การประเมินประสิทธิภาพ

สภาพแวดล้อมการทดสอบคือ Apple M2 Max ทดสอบจริงด้วยโปรไฟล์การตั้งค่า `bench` (เปิดการเชื่อมโยงเต็มรูปแบบพร้อมการปรับให้เหมาะสม) ผลลัพธ์ทุกเส้นทางผ่านการตรวจสอบลายพิมพ์นิ้วมือของผลลัพธ์แบบ deterministic ตรงกัน

- `record_hash`：8.24 ns/op, Throughput 121.40 M op/s
- `estimate_hash`：4.75 ns/op, Throughput 210.72 M op/s
- `admit_hash`：8.46 ns/op, Throughput 118.20 M op/s
- `estimate_batch`：3.08 ns/op, Throughput 324.28 M op/s
- `reset` เส้นทาง vector：3310.53 ns/op
- `reset` เส้นทาง scalar：3366.95 ns/op (เร็วกว่าประมาณ 1.02 เท่า ถูกจำกัดหลักๆ ด้วยแบนด์วิดท์การเขียนหน่วยความจำ)
- การใช้งาความจำคงที่：196608 B
