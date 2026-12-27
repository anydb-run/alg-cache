# tinylfu

ລະຫັດຕົກລົງຄວາມຖີ່ TinyLFU ເຊິ່ງໃຊ້ແຖບຄວາມຈຳກໍງາ, ຕັ້ງຮ່າງຈາກ Count-Min Sketch, Gatekeeper Bloom Filter ແລະ ການຫຼຸດຄ່າແບບຂ້າງຄົນລະທາງ, ຫັກລັກຕຳນານການສະແກນຄັ້ງດຽວໃນທາງໂຄສົງຄວາມຈຳທີ່ຕ່ຳຫຼາຍ, ເພື່ອເພີ່ມ cache hit rate.

ປະຈຳການໃນສະພາບແວດລ້ອມທີ່ບໍ່ມີ standard library, ການຫຼຸດຄ່າແບບຂ້າງຄົນລະທາງ ແລະ ການລ້າງຄ່າຖືກເລັ່ງໂດຍ vector instructions ຂອງ [fearless_simd](https://crates.io/crates/fearless_simd), hash ຂອງ key ມຸ້ນຕົ້ນສະບັບຖືກເກີດຈາກ [ihash](https://crates.io/crates/ihash), ບໍ່ມີ unsafe code ທັງໆປາ.

${ ./bench.md }

## ເດ໋ມອການໃຊ້

```rust
use tinylfu::TinyLfu;

fn main() {
  // ຕັ້ງຄ່າລະຫັດຕາມປະມານ 1024 ລາຍການທີ່ເຄັ່ງ.
  let mut filter = TinyLfu::new(1024);

  // ຈັບການເອກະສານ hot key ຫຼາຍຄັ້ງ, ຈັບການເອກະສານ cold key ຄັ້ງດຽວ.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // ຖາມການຄະດາຄວາມຖີ່ຂອງລາຍການດຽວ.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // ຕົກລົງພຽງໃນກໍລະນີຄວາມຖີ່ຂອງລາຍການທາງເລືອກສູງກວ່າລາຍການທີ່ຖືກແຍກອອກເທົ່ານັ້ນ.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // ຈັບການເອກະສານ batch ແລະ ຖາມ batch ຂອງ pre-hashed keys.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // ຫາກະທານການຫຼຸດຄ່າແບບຂ້າງຄົນລະທາງ sketch ໂດຍໃຊ້ vector instructions ແລະ ລ້າງ gatekeeper filter.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## ຄຳອະທິບາຍ interface

- `TinyLfu::new`: ຄາດຄະເນ automatic ກວ້າງຂອງ sketch, ລວດຂອງ gatekeeper ແລະ ເສດຈາກຫຼຸດຄ່າແບບຂ້າງຄົນລະທາງ ຕາມຂະໜາດ hot key ທີ່ຄາດໄວ້.
- `TinyLfu::with_params`: ກຳນົດຄ່າ sketch width, gatekeeper bit width ແລະ decay threshold ເອງ, ຮຽບຄ່າຂຶ້ນເປັນ power of two ອັດຕະໂນມັດ ແລະ ຕັບຕໍ່ zero ຫຼື ຕົວເລກທີ່ນ້ອຍຫຼາຍໂດຍ ane; ເມື່ອ gatekeeper bit width ເປັນ zero ຈະ skip gatekeeper filter, ເມື່ອ threshold ເປັນ zero ຈະ turn off automatic halving.
- `record_hash`, `record_key`: ຈັບການເອກະສານການໄປມາຄັ້ງດຽວ ແລະ ກັບຄວາມຖີ່ປັດຈຸບັນຫຼັງຈາກ saturation.
- `record_batch`: ຈັບການເອກະສານ batch pre-hashed keys, ໃນບຸນທີ່ຍັງບໍ່ໄດ້ trigger decay window ຈະໃຊ້ fast path ແບບ interleave.
- `estimate_hash`, `estimate_key`: ຖາມຄວາມຖີ່ປັດຈຸບັນຂອງລາຍການດຽວ.
- `estimate_batch`: ຖາມ batch ຕາມແບບ interleave ສຳລັບຄວາມຖີ່ຂອງ prefix ທີ່ overlap ຂອງ slice ການຄັ້ງ.
- `admit_hash`, `admit_key`: ກັບ true ເມື່ອຄວາມຖີ່ຂອງລາຍການທາງເລືອກສູງກວ່າລາຍການທີ່ຖືກແຍກອອກ.
- `reset`: ໃຊ້ vector instructions ຫາກະທານ sketch counter ເປັນຂ້າງຄົນລະທາງ, ລ້າງ gatekeeper filter ແລະ ຫາກະທານ sampling counter.
- `clear`: ລ້າງ sketch, gatekeeper filter ແລະ sampling counter.
- `memory_bytes`: ກັບເລກ byte ຂອງ heap memory ທີ່ sketch ແລະ gatekeeper buffer ຕັ້ນໃຊ້.

## ຈຸດສຳຄັນຂອງການອອກແບບ

- ການເລກຄວາມຖີ່ໃຊ້ 4-bit saturated counter, ເກນແຖບກຳນົດໄວ້ 15, ເພື່ອປ້ອງກັນ hot key ຫຼັກເອີກໄວ້ໄດ້ ແລະ ຮັກສາການໃຊ້ memory ໃຫ້ນ້ອຍສຸດ.
- ໃນແຕ່ລະ byte block ການຄັ້ງ ແບກ 4 counter ໃນນຸ້ງດຽວ, ການຖາມ ແລະ ການປັບດ່ຽວຄັ້ງຕົກໃນ cache line ດຽວກັນ, ແລະ ໃຫ້ເຫັນ byte array ດອກຈາກນອກເພື່ອມອບຄວາມກຳລັງ vector halving.
- Gatekeeper filter ຫັກລັກ key ທີ່ປາກົດຄັ້ງທຳອິດ, ປ້ອງກັນຄັບຄ່ວມການສະແກນຄັ້ງດຽວ ບໍ່ໃຫ້ສຸ່ມ main sketch, ຕອບການຫຼຸດຄ່າແບບຂ້າງຄົນລະທາງຈະລ້າງຄ່າເປັນ zero ຄຽງໆກັນ.
- ໂດຍປະຕິບັດ ຄຳກຳນົດ `std` ເພື່ອ probe vector instruction set ໃນ runtime, ເມື່ອປິດ default features ຈະ fallback ໄປ scalar path ທີ່ ane ທັງໆປາ, ຮັບໃຊ້ no_std ເຕັມໆປາ.
