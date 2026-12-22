# size_lru

Menyimpan objek berukuran variabel ke dalam cache berdasarkan anggaran byte. LHD memprioritaskan penghapusan entri dengan jumlah hit yang diharapkan per byte lebih rendah, berdasarkan interval akses terbaru dan riwayat hit.

Penyimpanan objek dapat menggunakan cache ini untuk menyimpan metadata atau shard yang sering diakses. Kunci cache harus menyertakan versi objek dan lokasi shard untuk menghindari pembacaan konten lama setelah penulisan tumpang-tindih.

## Penggunaan

Kode lengkap yang dapat dijalankan tersedia di [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Nilai yang akan dihapus dapat dibaca sebelum penghapusan
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Menghapus key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // Tulis satu entri lagi untuk memicu penghapusan
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parameter ukuran

`size` pada `set` menunjukkan jumlah byte yang digunakan oleh nilai itu sendiri. Cache secara otomatis menambahkan biaya tetap `ENTRY_OVERHEAD` (96 byte) untuk setiap entri dan memasukkannya ke dalam anggaran.

Sebuah entri beserta biayanya tidak akan ditulis jika melebihi anggaran. Jika kunci tersebut sudah ada, entri lama akan dihapus dan callback akan dipicu.

Anggaran hanya membatasi total pembukuan entri. Ruang cadangan kontainer, tabel statistik, dan alokasi heap yang tidak dilaporkan akan memengaruhi penggunaan memori aktual. Saat menyimpan objek besar, biaya dapat dihitung per shard untuk menghindari pemotongan panjang yang melebihi rentang `u32`.

## Callback penghapusan

`OnRm` dipicu sebelum penghapusan atau penggantian; nilai yang akan dihapus dapat dibaca melalui `cache.peek(key)`. Callback hanya mendapatkan referensi baca-saja ke cache dan tidak dapat mengubah status cache. Penulisan tumpang-tindih yang masih muat tidak memicu callback.

Jika callback tidak diperlukan, gunakan `Lhd::new(max)`. Callback default `NoOnRm` tidak menghasilkan tindakan tambahan.

## Antarmuka

- `Lhd::new(max)`: Membuat cache dengan anggaran byte yang ditentukan.
- `Lhd::with_on_rm(max, on_rm)`: Membuat cache dengan callback penghapusan.
- `get(&mut self, key)`: Membaca nilai dan memperbarui statistik hit.
- `peek(&self, key)`: Membaca nilai tanpa memperbarui statistik hit.
- `set(&mut self, key, val, size)`: Menulis atau memperbarui entri; memicu penghapusan jika melebihi anggaran.
- `rm(&mut self, key)`: Menghapus berdasarkan kunci.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Melihat atau menyesuaikan anggaran byte secara dinamis (saat diperkecil, penghapusan LHD dilakukan segera dan `OnRm` dipicu), serta melihat jumlah entri dan apakah cache kosong.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Pengambilan sampel memori bebas lintas platform (Linux menggabungkan cgroup v2 dan `/proc/meminfo`, macOS membaca `host_statistics64`) serta pengontrol penyesuaian kapasitas adaptif dengan batas atas-bawah, pembagian shard merata, dan peredam histeresis.
- `SizeLru`: Antarmuka cache umum, yang telah diimplementasikan oleh `Lhd` dan `NoCache`.
- `NoCache`: Cache no-op, dapat digunakan untuk menonaktifkan cache dalam kode generik atau sebagai baseline.
- `ENTRY_OVERHEAD`: Konstanta biaya tetap per entri.

## Desain

- Metadata yang sering diakses dan data yang jarang diakses dipisahkan. Saat pengambilan sampel untuk penghapusan, hanya array metadata berukuran 16 byte per entri yang dipindai, mengurangi cache line miss.
- Indeks menggabungkan hash 32-bit dan slot 32-bit ke dalam satu `u64`. Kunci hanya disimpan di payload untuk menghindari pengklonan berulang. Pengindeksan linear yang dipadukan dengan penghapusan bergeser ke belakang mencegah penumpukan tombstone.
- Payload menyimpan nilai hash dari kunci, sehingga tidak perlu memindai ulang jalur objek saat menghapus atau memindahkan entri di akhir.
- Selama cold start, tabel kepadatan baca-saja digunakan bersama. Array hit, penghapusan, dan kepadatan untuk setiap kategori usia dialokasikan sesuai kebutuhan. Peluruhan berkala hanya menangani kategori yang telah diaktifkan.
- Cache kecil menelusuri kandidat, sedangkan cache besar mengambil sampel secara acak, dengan membandingkan paling banyak 256 entri. Proses dapat dihentikan jika kepadatan nol ditemukan. Saat memperbesar entri yang sudah ada, entri tersebut dipindahkan keluar dari set kandidat terlebih dahulu untuk menghindari penghapusan segera.

## Kompleksitas

Saat distribusi hash seragam dan panjang kunci tetap, waktu yang diharapkan untuk kueri dan penghapusan adalah O(1). Jika satu penulisan menghapus e entri, waktu amortisasi yang diharapkan adalah O(1 + e). Kunci yang panjang juga memerlukan biaya hash dan perbandingan. Callback, destruktor, dan pembaruan statistik berkala juga memengaruhi latensi per operasi.

Penyusunan array dan indeks yang berurutan sebanding dengan jumlah entri puncak historis, dan kapasitas tetap dipertahankan setelah penghapusan. Setiap array statistik berukuran 16 KiB; jika semuanya diaktifkan, setiap instans menggunakan total 672 KiB.

Mengandalkan [fastrand](https://crates.io/crates/fastrand) untuk pengambilan sampel dan [ihash](https://crates.io/crates/ihash) untuk menghitung hash.

## Latar belakang

Pada tahun 1966, László Bélády mengusulkan strategi penghapusan cache optimal MIN/OPT: menghapus entri yang paling lama tidak akan diakses di masa depan. Strategi ini memerlukan pengetahuan tentang permintaan masa depan sehingga tidak dapat diimplementasikan secara langsung.

Pada tahun 2018, Nathan Beckmann dan rekan-rekannya mempublikasikan [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) di NSDI. Mereka memodelkan penghapusan cache sebagai masalah optimisasi untuk memaksimalkan jumlah hit dengan memori tetap, menggunakan riwayat akses untuk memperkirakan jumlah hit yang diharapkan, lalu membaginya dengan ukuran entri untuk mendapatkan kepadatan hit, yang kemudian digunakan untuk memilih objek yang akan dihapus.
