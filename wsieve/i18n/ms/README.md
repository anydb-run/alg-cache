# wsieve

Perpustakaan cache dwi had (bilangan entri dan jumlah pemberat) yang padat berasaskan algoritma penyingkiran SIEVE (NSDI 2024), menyokong `no_std` dan `alloc`.

Secara dalaman, ia menggunakan satu tatasusunan slot untuk menyimpan kunci, nilai, pemberat, tanda capaian dan pautan baris giliran, digandingkan dengan `HashTable<u32>` daripada [hashbrown](https://crates.io/crates/hashbrown) dan `IHasher` daripada [ihash](https://crates.io/crates/ihash) untuk mengindeks slot. Setiap kunci hanya disimpan sekali; pada capaian hit, hanya `visited` ditetapkan, nod senarai berantai tidak dialihkan; kursor penyingkiran `hand` mengimbas dari hujung paling lama ke hujung paling baharu, memberikan peluang kedua kepada entri yang telah dicapai.

## Penilaian prestasi

Persekitaran penilaian ialah Apple M2 Max, menggunakan fail konfigurasi `bench` (dioptimumkan apabila pautan penuh diaktifkan), membandingkan LRU senarai berantai dua hala yang menggunakan jadual cincang lapisan dasar yang sama di bawah taburan Zipf (ruang kunci lapan kali ganda kapasiti, 200,000 operasi).

- Kapasiti 4096, had atas pemberat 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), kadar kegagalan 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), kadar kegagalan 26.88%
  - Nisbah masa: 1.00 kali, kadar kegagalan berkurang sebanyak 3.49 mata peratusan
- Kapasiti 16384, had atas pemberat 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), kadar kegagalan 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), kadar kegagalan 25.40%
  - Nisbah pecutan: 1.06 kali, kadar kegagalan berkurang sebanyak 0.98 mata peratusan

## Ciri-ciri

- Mengekalkan secara ketat dua invarian `len() <= max_entry()` dan `weight() <= max_weight()`
- Penubuhan menolak had sifar dan had entri yang melebihi `u32::MAX`; penulisan atau pengemaskinian menolak pemberat yang melebihi `max_weight`, dan jika gagal, keadaan cache sedia ada tidak diubah
- Laluan capaian tanpa penyusunan semula senarai berantai dan tanpa peruntukan heap tambahan; menyokong pertanyaan dengan kunci pinjaman
- Menyediakan antara muka penulisan callback `insert_on_evict` untuk mengelakkan peruntukan `Vec` dalam laluan penyingkiran berfrekuensi tinggi
- Menyokong entri pemberat sifar, tetapi masih tertakluk pada had bilangan entri
- Menggunakan semula memori melalui senarai berantai slot kosong; `shrink_to_fit` boleh mengitar semula slot kosong di hujung dan memampatkan indeks
- Pelaksanaan Rust yang selamat sepenuhnya, tanpa `unsafe`

## Demonstrasi penggunaan

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Tandakan page:1 sebagai telah dicapai, supaya ia diberi peluang kedua semasa imbasan penyingkiran.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Selepas memasukkan page:4, jumlah pemberat melebihi had (1200 > 1024), maka page:2 yang tidak dicapai disingkirkan.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Penulisan yang melebihi had pemberat akan ditolak, dan entri sedia ada tidak diubah.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Penerangan antara muka

- `WSieve`: Teras cache
  - Penubuhan dan keadaan: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Pertanyaan: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Penulisan dan pemadaman: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: Hasil pulangan `insert`, termasuk `replaced` dan `evicted_li`
- `Iter`: Iterador yang menelusuri entri yang masih berada dalam cache mengikut urutan dari baharu ke lama, tanpa mengubah tanda capaian
- `Error`: Enum ralat (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), melaksanakan `Display` dan `core::error::Error`
