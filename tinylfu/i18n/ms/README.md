# tinylfu

Penapis penerimaan frekuensi TinyLFU berasaskan memori tetap, menggunakan Count-Min Sketch, penapis Bloom pengawal, dan peluruhan separuh berkala untuk menghalang trafik imbasan sekali pada penggunaan memori yang sangat rendah, sekaligus meningkatkan kadar padan cache.

Sokongan untuk beroperasi dalam persekitaran tanpa pustaka piawai; peluruhan separuh dan reset sifar dipercepatkan melalui arahan vektor [fearless_simd](https://crates.io/crates/fearless_simd), hash kekunci asal disediakan oleh [ihash](https://crates.io/crates/ihash), dan keseluruhan aliran bebas daripada sebarang kod tidak selamat.

${ ./bench.md }

## Demonstrasi Penggunaan

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inisialisasi penapis mengikut anggaran kira-kira 1024 item aktif.
  let mut filter = TinyLfu::new(1024);

  // Rakam kekunci panas beberapa kali, kekunci sejuk sekali sahaja.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Tanya anggaran frekuensi bagi satu item.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Terima calon hanya apabila frekuensinya lebih tinggi secara mutlak berbanding item yang dilucutkan.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Rakam dan tanya dalam kumpulan bagi kekunci ber-hash awal.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Lipat dua sketsa menggunakan arahan vektor dan kosongkan penapis pengawal.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Penerangan Antaramuka

- `TinyLfu::new`: Menurunkan lebar sketsa, lebar bit pengawal, dan ambang lipatan dua secara automatik mengikut anggaran saiz kekunci panas.
- `TinyLfu::with_params`: Nyatakan lebar sketsa, lebar bit pengawal, dan ambang peluruhan secara eksplisit; nilai dibundarkan ke atas kepada kuasa dua dan ditangani secara selamat untuk nilai sifar atau parameter yang sangat kecil; apabila lebar bit pengawal sifar, penapisan pengawal diabaikan, dan apabila ambang sifar, peluruhan separuh automatik dimatikan.
- `record_hash`, `record_key`: Rakam satu akses dan return anggaran frekuensi semasa selepas jenuh.
- `record_batch`: Rakam kekunci ber-hash awal secara beramai-ramai; gunakan laluan pantas selang-seli dalam julat yang belum mencetus tingkap peluruhan.
- `estimate_hash`, `estimate_key`: Tanya anggaran frekuensi semasa bagi satu item.
- `estimate_batch`: Tanya anggaran frekuensi bagi prefiks bertindih antara dua slice secara selang-seli dalam kumpulan.
- `admit_hash`, `admit_key`: Return benar apabila frekuensi calon lebih tinggi secara mutlak berbanding item yang dilucutkan.
- `reset`: Gunakan arahan vektor untuk melipat dua semua kiraan sketsa secara seragam, reset penapis pengawal ke sifar, dan lipat dua kiraan sampel.
- `clear`: Reset sketsa, penapis pengawal, dan kiraan sampel ke sifar.
- `memory_bytes`: Return bilangan bait memori tumpuan yang digunakan oleh penapis sketsa dan penapis pengawal.

## Nukilan Reka Bentuk

- Kiraan frekuensi menggunakan kiraan jenuh 4 bit dengan had tetap 15, menghalang kekunci hotspot daripada memonopoli jangka panjang dan mengekalkan penggunaan memori yang sangat kecil.
- Setiap blok 8 bait membungkus empat baris kiraan; satu query dan update jatuh dalam satu baris cache yang sama, sambil memaparkan tatasusunan bait berterusan kepada pihak luar untuk menampung operasi lipat dua vektor.
- Penapis pengawal menghalang kekunci yang pertama kali muncul, mengelakkan data imbasan sekali daripada mengotorkan sketsa utama; ia direset ke sifar secara serentak semasa peluruhan separuh.
- Ciri `std` diaktifkan secara lalai untuk mengesan set arahan vektor secara dinamik; setelah ciri lalai dimatikan, sistem jatuh kembali ke laluan skalar selamat sepenuhnya dan kekal sepenuhnya serasi dengan persekitaran tanpa pustaka piawai.
