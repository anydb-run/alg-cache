# heavy_keeper

Pelacak kunci panas memori persisten untuk lingkungan `no_std`, mengimplementasikan algoritma peluruhan eksponensial HeavyKeeper.

Menyimpan sidik jari dan hitungan dalam tabel bucket SoA berukuran tetap, dilengkapi heap minimum terbatas untuk memelihara Top-K; penulisan kunci dingin tanpa alokasi heap.

Mendukung percepatan peluruhan massal dan estimasi massal melalui [fearless_simd](https://crates.io/crates/fearless_simd), dengan perhitungan hash menggunakan [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Fitur

- Penggunaan memori tetap: tabel bucket menyimpan `fp_li` dan `count_li` secara terpisah; kapasitas tabel dan slot Top-K ditentukan saat pembuatan
- Peluruhan eksponensial: menghitung probabilitas peluruhan melalui tabel pencarian tetap pada saat kompilasi; menyertakan sumber pseudo-acak `xorshift64*` deterministik; tanpa operasi titik mengambang saat runtime
- Nol alokasi kunci dingin: salinan byte kunci hanya dialokasikan saat kunci masuk atau menggantikan entri dalam heap minimum terbatas
- Vektorisasi portabel: melaksanakan peluruhan separuh umur massal dan estimasi frekuensi massal melalui `fearless_simd`; secara otomatis beralih ke implementasi skalar saat `std` dinonaktifkan
- Nol kode tidak aman: ditulis sepenuhnya dalam Rust aman; parameter di batas pengecualian secara otomatis dibatasi; tidak memicu panik

## Contoh penggunaan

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

  // Menampilkan kapasitas tabel tetap, ambang batas heap, dan nilai estimasi per kunci
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Melakukan estimasi massal terhadap sekumpulan hash yang telah dihitung sebelumnya
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Menampilkan kunci panas berdasarkan urutan menurun nilai hitungan
  println!("top_li        : {:?}", tracker.top_li());

  // Melakukan peluruhan separuh umur secara menyeluruh, lalu mengosongkan untuk digunakan kembali
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Deskripsi antarmuka

- `HeavyKeeper::new(k, width, depth)`: membuat pelacak dengan batas Top-K, lebar bucket, dan jumlah baris yang ditentukan; lebar dan jumlah baris dibatasi secara otomatis, dengan lebar dibulatkan ke atas menjadi pangkat dua
- `HeavyKeeper::with_k(k)`: membuat pelacak dengan konfigurasi residensi L1 default
- `record(key)`: menghitung hash dan mencatat satu kemunculan kunci, lalu mengembalikan frekuensi estimasi saat ini
- `record_with_hash(hash, key)`: mencatat kemunculan kunci menggunakan hash yang telah dihitung sebelumnya; hanya mengakses heap minimum jika kemungkinan masuk ke Top-K
- `record_hash(hash)`: hanya memperbarui hitungan tabel bucket, tanpa menyentuh heap Top-K
- `estimate(key)`: mengembalikan frekuensi estimasi kunci saat ini
- `estimate_hash(hash)`: mengembalikan frekuensi estimasi berdasarkan hash yang telah dihitung sebelumnya
- `estimate_batch(hash_li, out)`: melakukan estimasi vektor massal terhadap frekuensi hash dalam rentang awalan umum
- `decay_all()`: menggunakan `fearless_simd` untuk menggeser seluruh hitungan bucket dan Top-K ke kanan sebanyak satu bit (separuh), serta menghapus entri yang menjadi nol
- `decay_all_scalar()`: implementasi referensi skalar untuk peluruhan separuh umur menyeluruh, digunakan sebagai pembanding validasi
- `top_li()`: mengembalikan irisan kunci panas beserta hitungannya, diurutkan berdasarkan frekuensi estimasi secara menurun
- `min_top_count()`: mengembalikan hitungan minimum dari heap minimum yang penuh; mengembalikan nol jika heap belum penuh atau batasnya nol
- `clear()`: mengosongkan tabel bucket, Top-K, dan status sumber acak
- `memory_bytes()`: mengembalikan kapasitas byte tetap untuk tabel bucket dan slot Top-K, tidak termasuk byte variabel yang telah dialokasikan untuk kunci panas
