# tinylfu

Penyaring admission frekuensi TinyLFU bermemori tetap, berbasis Count-Min Sketch, penyaring Bloom gatekeeper, dan peluruhan pengurangan setengah periodik, memblokir lalu lintas pemindaian sekali jalan dengan overhead memori yang sangat rendah, dan meningkatkan rasio kena cache.

Mendukung eksekusi di lingkungan tanpa pustaka standar; peluruhan pengurangan setengah dan pengosongan dipercepat melalui instruksi vektor [fearless_simd](https://crates.io/crates/fearless_simd), hash kunci mentah disediakan oleh [ihash](https://crates.io/crates/ihash), tanpa kode tidak aman di sepanjang proses.

${ ./bench.md }

## Contoh Penggunaan

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inisialisasi penyaring dengan sekitar 1024 item aktif.
  let mut filter = TinyLfu::new(1024);

  // Catat kunci panas beberapa kali, kunci dingin sekali.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Kumpulkan estimasi frekuensi untuk item tunggal.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Terima hanya jika frekuensi kandidat ketat lebih tinggi dari item yang dieliminasi.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Catat massal dan kumpulkan estimasi untuk kunci prahash.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Kurangkan setengah sketsa dan kosongkan penyaring gatekeeper melalui instruksi vektor.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Deskripsi Antarmuka

- `TinyLfu::new`: Menurunkan lebar sketsa, lebar bit gatekeeper, dan ambang pengurangan setengah secara otomatis berdasarkan skala kunci panas yang diharapkan.
- `TinyLfu::with_params`: Menentukan secara eksplisit lebar sketsa, lebar bit gatekeeper, dan ambang peluruhan; pembulatan ke atas ke pangkat dua dilakukan secara otomatis, nilai nol atau parameter sangat kecil ditangani dengan aman; jika lebar bit gatekeeper bernilai nol, penyaringan gatekeeper dilewati, dan jika ambang bernilai nol, pengurangan setengah otomatis dimatikan.
- `record_hash`, `record_key`: Mencatat satu akses dan mengembalikan estimasi frekuensi saat ini setelah saturasi.
- `record_batch`: Mencatat massal kunci prahash; menggunakan jalur cepat interleave dalam rentang yang belum memicu jendela peluruhan.
- `estimate_hash`, `estimate_key`: Mengambil estimasi frekuensi saat ini untuk item tunggal.
- `estimate_batch`: Mengambil estimasi frekuensi secara massal untuk prefix tumpang-tindih dua slice menggunakan cara interleave.
- `admit_hash`, `admit_key`: Mengembalikan benar ketika frekuensi kandidat ketat lebih tinggi dari item yang dieliminasi.
- `reset`: Mengkurangkan setengah seluruh penghitung sketsa melalui instruksi vektor, mengosongkan penyaring gatekeeper, dan mengkurangkan setengah penghitung sampel.
- `clear`: Mengosongkan sketsa, penyaring gatekeeper, dan penghitung sampel.
- `memory_bytes`: Mengembalikan jumlah byte memori tumpukan yang digunakan oleh buffer sketsa dan gatekeeper.

## Poin Desain

- Penghitung frekuensi menggunakan penghitung jenuh empat bit dengan batas atas tetap lima belas, mencegah kunci hotspot mendominasi jangka panjang dan menjaga penggunaan memori tetap sangat kecil.
- Setiap blok delapan byte mengemas empat baris penghitung; satu kali kueri dan satu kali pembaruan jatuh dalam baris cache yang sama, sementara secara eksternal menampilkan array byte kontinu untuk mendukung pengurangan setengah vektor.
- Penyaring gatekeeper memblokir kunci yang baru pertama kali muncul, mencegah data pemindaian sekali jalan mencemari sketsa utama; saat pengurangan setengah, gatekeeper turut dikosongkan.
- Secara default, fitur `std` diaktifkan untuk mendeteksi set instruksi vektor secara dinamis; setelah fitur default dimatikan, eksekusi kembali ke jalur skalar murni yang aman, dengan kompatibilitas penuh terhadap lingkungan tanpa pustaka standar.
