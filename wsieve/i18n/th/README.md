# wsieve

ไลบรารีแคชแบบกะทัดรัดที่มีเพดานคู่ (จำนวนรายการและน้ำหนักรวม) บนพื้นฐานอัลกอริทึม SIEVE eviction (NSDI 2024) รองรับ `no_std` และ `alloc`

ภายในใช้ช่องสล็อตแบบเดียวจัดเก็บ key, value, น้ำหนัก, แฟลกการเข้าถึง และลิงก์คิว ใช้นี้ [hashbrown](https://crates.io/crates/hashbrown) `HashTable<u32>` ควบคู่กับ [ihash](https://crates.io/crates/ihash) `IHasher` เป็นดัชนีสล็อต แต่ละ key เก็บเพียงครั้งเดียว เมื่ออ่านได้ (hit) จะตั้งแฟลก `visited` เท่านั้นโดยไม่ขยับโหนดลิงก์ลิสต์; ตัวชี้ eviction `hand` สแกนจากฝั่งเก่าสุดไปทางฝั่งใหม่สุด เพื่อให้รายการที่เคยถูกเข้าถึงมีโอกาสครั้งที่สอง

## ประเมินประสิทธิภาพ

สภาพแวดล้อมทดสอบเป็น Apple M2 Max ใช้โปรไฟล์ `bench` (opti-ze เมื่อเปิด full link) เปรียบเทียบกับ doubly-linked-list LRU บนตารางแฮชพื้นฐานเดียวกัน ภายใต้การแจกแจง Zipf (ขนาด key space แปดเท่าความจุ จำนวนการดำเนินการ 200,000 ครั้ง)

- ความจุ 4096 เพดานน้ำหนัก 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s) อัตรา miss 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s) อัตรา miss 26.88%
  - อัตราส่วนเวลา: 1.00 เท่า อัตรา miss ลดลง 3.49 จุดร้อยละ
- ความจุ 16384 เพดานน้ำหนัก 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s) อัตรา miss 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s) อัตรา miss 25.40%
  - อัตราเร่ง: 1.06 เท่า อัตรา miss ลดลง 0.98 จุดร้อยละ

## ฟีเจอร์

- รักษาสมาธิการคู่ `len() <= max_entry()` และ `weight() <= max_weight()` อย่างเคร่งครัด
- การสร้างจะปฏิเสธเพดานเป็นศูนย์และจำนวนรายการสูงสุดที่เกิน `u32::MAX`; การเขียนหรืออัปเดตจะปฏิเสธน้ำหนักที่เกิน `max_weight` และจะไม่เปลี่ยนสถานะแคชเดิมหากการดำเนินการล้มเหลว
- ทางเดิน hit ไม่มีการจัดเรียงลิงก์ลิสต์ใหม่และไม่มีการจัดสรร heap เพิ่มเติม รองรับการจัดหาโดย borrow key
- มีอินเทอร์เฟซเขียนแบบ callback `insert_on_evict` ซึ่งหลีกเลี่ยงการจัดสรร `Vec` บนทางเดิน eviction ความถี่สูง
- รองรับการรับรายการน้ำหนักศูนย์ อยู่ภายใต้ข้อจำกัดจำนวนรายการสูงสุด
- ใช้ลิงก์ลิสต์สล็อตว่างเพื่อใช้ประโยชน์หน่วยความจำซ้ำ `shrink_to_fit` สามารถกู้คืนสล็อตว่างท้ายและบีบอัดดัชนี
- เป็นการเขียน Rust แบบ safe ล้วน ไม่มี `unsafe` เลย

## ตัวอย่างการใช้งาน

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // กำหนดให้ page:1 ถูกเข้าถึงแล้ว เมื่อสแกน eviction จะเก็บไว้เป็นโอกาสครั้งที่สอง
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // หลังแทรก page:4 น้ำหนักรวมเกินเพดาน (1200 > 1024) จึง eviction page:2 ที่ยังไม่ได้ถูกเข้าถึง
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // การเขียนที่เกินเพดานน้ำหนักจะถูกปฏิเสธ และไม่เปลี่ยนรายการเดิม
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## คำอธิบายอินเทอร์เฟซ

- `WSieve`: โครงสร้างหลักของแคช
  - การสร้างและสถานะ: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - การค้นหา: `get`, `get_mut`, `peek`, `contains`, `iter`
  - การเขียนและลบ: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: ค่าที่คืนจาก `insert` ประกอบด้วย `replaced` และ `evicted_li`
- `Iter`: ตัว iterator ท่องรายการที่คั่วอยู่ตามลำดับจากใหม่ไปเก่า ไม่แก้ไขแฟลกการเข้าถึง
- `Error`: enum ข้อผิดพลาด (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`) implements `Display` และ `core::error::Error`
