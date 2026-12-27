# wsieve

Pustaka cache kompak dengan batas ganda (jumlah entri dan total bobot) berbasis algoritma penggantian SIEVE (NSDI 2024), mendukung `no_std` dan `alloc`.

Secara internal menggunakan satu array slot untuk menyimpan kunci, nilai, bobot, penanda akses, dan tautan antrean, dipadukan dengan `HashTable<u32>` dari [hashbrown](https://crates.io/crates/hashbrown) dan `IHasher` dari [ihash](https://crates.io/crates/ihash) untuk mengindeks slot. Setiap kunci hanya disimpan satu salinan; saat kecocokan baca, hanya bit `visited` yang disetel, node linked list tidak dipindahkan; kursor penggantian `hand` memindai dari sisi paling lama ke paling baru, memberikan kesempatan kedua bagi entri yang telah diakses.

## Evaluasi Kinerja

Lingkungan evaluasi menggunakan Apple M2 Max dengan konfigurasi `bench` (optimasi diaktifkan saat penautan penuh), membandingkan dengan LRU linked list dua arah yang berbagi tabel hash sebagai lapisan bawah, di bawah distribusi Zipf (ruang kunci delapan kali kapasitas, dua ratus ribu operasi).

- Kapasitas 4096, batas bobot 16384:
  - `wsieve`: 11,84 ns/op (84,45 Mops/s), tingkat kegagalan 23,39%
  - LRU: 11,84 ns/op (84,44 Mops/s), tingkat kegagalan 26,88%
  - Rasio waktu: 1,00 kali, tingkat kegagalan berkurang 3,49 poin persentase
- Kapasitas 16384, batas bobot 65536:
  - `wsieve`: 11,68 ns/op (85,62 Mops/s), tingkat kegagalan 24,42%
  - LRU: 12,36 ns/op (80,90 Mops/s), tingkat kegagalan 25,40%
  - Rasio percepatan: 1,06 kali, tingkat kegagalan berkurang 0,98 poin persentase

## Fitur

- Menjaga secara ketat dua invarian: `len() <= max_entry()` dan `weight() <= max_weight()`
- Konstruktor menolak batas nol dan batas entri yang melebihi `u32::MAX`; operasi tulis atau pembaruan menolak bobot yang melebihi `max_weight`, dan jika gagal, status cache yang ada tidak diubah
- Jalur kecocokan tanpa penataan ulang linked list maupun alokasi heap tambahan; mendukung kueri dengan kunci yang dipinjam
- Menyediakan antarmuka tulis callback `insert_on_evict` untuk menghindari alokasi `Vec` pada jalur penggantian berkelembah tinggi
- Mendukung entri dengan bobot nol, namun tetap tunduk pada batas jumlah entri
- Menggunakan kembali memori melalui linked list slot kosong; `shrink_to_fit` dapat mereklamasi slot kosong di bagian akhir dan memadatkan indeks
- Implementasi Rust yang sepenuhnya aman, tanpa `unsafe`

## Contoh Penggunaan

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Tandai page:1 sebagai telah diakses, dipertahankan selama pemindaian penggantian sebagai kesempatan kedua.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Setelah menyisipkan page:4, total bobot melebihi batas (1200 > 1024), sehingga page:2 yang belum diakses diganti.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Penulisan yang melebihi batas bobot akan ditolak dan tidak mengubah entri yang sudah ada.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Deskripsi Antarmuka

- `WSieve`: komponen utama cache
  - Konstruktor dan status: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Kueri: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Tulis dan hapus: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: hasil pengembalian dari `insert`, berisi `replaced` dan `evicted_li`
- `Iter`: iterator yang menelusuri entri yang masih ada dari yang terbaru ke yang terlama, tanpa mengubah penanda akses
- `Error`: enumerasi kesalahan (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), mengimplementasikan `Display` dan `core::error::Error`
