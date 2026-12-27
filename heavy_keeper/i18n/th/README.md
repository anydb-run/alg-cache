# heavy_keeper

เครื่องติดตามคีย์ร้อนในหน่วยความจำถาวรสำหรับสภาพแวดล้อม `no_std` โดยใช้อัลกอริทึมการสลายตัวเชิงเอกซ์โพเนนเชียลของ HeavyKeeper

ใช้ตารางถัง SoA ขนาดคงที่จัดเก็บ fingerprint และค่า count พร้อม bounded min-heap สำหรับรักษา Top-K ทำให้คีย์เย็นเขียนข้อมูลได้โดยไม่เกิด heap allocation

รองรับการเร่งความเร็ว batch decay และ batch estimation ผ่าน [fearless_simd](https://crates.io/crates/fearless_simd) โดยคำนวณแฮชใช้ [ihash](https://crates.io/crates/ihash)

${ ./bench.md }

## คุณสมบัติ

- พื้นที่หน่วยความจำคงที่: ตารางถังจัดเก็บแยกตาม `fp_li` และ `count_li` ความจุของตารางและช่อง Top-K ถูกกำหนดเมื่อสร้าง
- การสลายตัวเชิงเอกซ์โพเนนเชียล: คำนวณความน่าจะเป็นการสลายด้วยตาราง lookup แบบ fixed-point ที่ compile-time มีแหล่งสุ่มเทียมแบบ deterministic `xorshift64*` ในตัว โดยไม่มี floating-point operation ขณะ runtime
- คีย์เย็น allocation ศูนย์: แบ่ง byte copy ของคีย์เฉพาะเมื่อคีย์เข้าหรือแทนที่ใน bounded min-heap
- การเวกเตอร์ไลซ์ที่พอร์เตเบิล: ดำเนิน batch half-life decay และ batch frequency estimation ผ่าน `fearless_simd` และจะ fallback ไปยัง scalar implementation อัตโนมัติเมื่อปิด `std`
- ไม่ใช้ unsafe code: เขียนด้วย safe Rust ล้วน พารามิเตอร์ที่เกินขอบเขตจะถูก clamp อัตโนมัติ ไม่เกิด panic

## ตัวอย่างการใช้งาน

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

  // แสดงค่าความจุตารางคงที่ เกณฑ์ของ heap และค่าประมาณสำหรับคีย์เดียว
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // ประมาณค่าความถี่แบบ batch สำหรับชุด hash ที่คำนวณไว้ล่วงหน้า
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // แสดงคีย์ร้อนเรียงตามค่า count จากมากไปน้อย
  println!("top_li        : {:?}", tracker.top_li());

  // ดำเนิน half-life decay ทั้งหมดแล้วล้างให้พร้อมใช้ใหม่
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## คำอธิบาย API

- `HeavyKeeper::new(k, width, depth)`: สร้าง tracker พร้อมกำหนดขีดจำกัด Top-K ความกว้างถัง และจำนวนแถว; ความกว้างและจำนวนแถวจะถูก clamp อัตโนมัติ โดยความกว้างจะ roundup เป็นกำลังสอง
- `HeavyKeeper::with_k(k)`: สร้าง tracker ด้วยค่ากำหนด default L1 residency
- `record(key)`: คำนวณ hash และบันทึกการปรากฏของคีย์หนึ่งครั้ง โดยคืนค่าความถี่ประมาณปัจจุบัน
- `record_with_hash(hash, key)`: ใช้ hash ที่คำนวณไว้ล่วงหน้างบันทึกการปรากฏของคีย์ โดยเข้าถึง min-heap เฉพาะเมื่ออาจเข้า Top-K
- `record_hash(hash)`: อัปเดตเฉพาะค่า count ในตารางถัง โดยไม่แตะต้อง Top-K heap
- `estimate(key)`: คืนค่าความถี่ประมาณปัจจุบันของคีย์
- `estimate_hash(hash)`: คืนค่าความถี่ประมาณจาก hash ที่คำนวณไว้ล่วงหน้า
- `estimate_batch(hash_li, out)`: คำนวณความถี่ batch แบบเวกเตอร์ไลซ์สำหรับ hash ในช่วง common prefix
- `decay_all()`: ใช้ `fearless_simd` เพื่อ shift-right ลดค่า count ในตารางถังและ Top-K ทั้งหมดลงครึ่ง แล้วลบ entries ที่เป็นศูนย์
- `decay_all_scalar()`: half-life แบบ scalar reference implementation สำหรับตรวจสอบเทียบ
- `top_li()`: คืนค่า slice ของคีย์ร้อนเรียงตามความถี่ประมาณจากมากไปน้อยพร้อมค่า count
- `min_top_count()`: คืนค่า count ต่ำสุดของ min-heap เมื่อ heap เต็ม ถ้ายังไม่เต็มหรือขีดจำกัดเป็นศูนย์ให้คืนค่าศูนย์
- `clear()`: ล้างตารางถัง Top-K และสถานะของแหล่งสุ่มเทียม
- `memory_bytes()`: คืนค่าความจุไบต์คงที่ของตารางถังและช่อง Top-K โดยไม่รวมเนื้อหาไบต์ความยาวผันแปรของคีย์ร้อนที่จัดเก็บไว้
