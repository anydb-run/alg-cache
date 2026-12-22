# s3fifo

Cache memori single-thread S3-FIFO yang tahan polusi pemindaian, dengan penagihan berdasarkan bobot byte.

Berdasarkan struktur tiga antrean S3-FIFO (antrean small menyerap pemindaian sekuensial sekali jalan, antrean main menyimpan entri hot berfrekuensi tinggi, dan antrean ghost mencatat ringkasan entri yang dikeluarkan dari small untuk memungkinkan promosi langsung saat diakses kembali), cache ini secara ketat menjaga agar total penggunaan byte tidak melebihi batas saat penulisan dan pengeluaran. Secara internal menggunakan indeks hash tunggal, antrean ganda invasif, dan penggunaan ulang slot untuk menghindari kloning kunci serta perhitungan hash berulang pada jalur hot.

## Contoh penggunaan

```rust
use s3fifo::S3Fifo;

fn main() {
  // Membuat cache dengan batas maksimal 1000 byte (antrean small sekitar 100 byte, antrean main sekitar 900 byte).
  let mut cache = S3Fifo::new(1000);

  // Menulis entri hot dan meningkatkan frekuensi akses melalui `get`.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // `peek` hanya membaca nilai dan tidak meningkatkan frekuensi akses.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Pemindaian sekuensial sekali jalan mengisi antrean small, tidak akan mengeluarkan entri hot dari antrean main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Mengurangi anggaran saat runtime; bagian yang berlebih akan segera dikeluarkan sesuai kebijakan.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Menghapus entri secara aktif dan mengosongkan cache.
  let removed = cache.remove(&3);
  println!("removed key 3: {removed:?}");
  cache.clear();
  println!(
    "after clear -> empty: {}, used_byte: {}",
    cache.is_empty(),
    cache.used_byte()
  );
}
```

## Deskripsi antarmuka

- `S3Fifo::new`: Membuat instansi cache dengan anggaran byte maksimal yang ditentukan (batas bawah 1 byte).
- `max_byte` dan `used_byte`: Memeriksa batas anggaran saat ini dan jumlah byte yang telah digunakan.
- `len` dan `is_empty`: Memeriksa jumlah entri yang masih ada saat ini dan status kekosongan.
- `set_max_byte`: Menyesuaikan anggaran byte secara dinamis dan segera mengeluarkan entri yang berlebih.
- `get` dan `peek`: Membaca nilai cache; `get` akan menambah hitungan frekuensi, sedangkan `peek` tidak mengubah status pengeluaran.
- `insert`: Menulis atau menimpa entri berdasarkan `weight_byte` yang ditentukan; jika satu entri melebihi batas, kunci lama akan dihapus dan mengembalikan `false`.
- `remove` dan `clear`: Menghapus kunci yang ditentukan dan melepaskan hitungan byte, atau mengosongkan semua entri serta catatan ghost.

## Dependensi

- [ihash](https://crates.io/crates/ihash)
