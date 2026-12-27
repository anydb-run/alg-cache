# size_lru

Simpan objek panjang berubah dalam cache mengikut bajet bait. LHD mengutamakan penyingkiran entri yang mempunyai purata bilangan padanan per bait yang lebih rendah, berdasarkan selang akses terkini dan sejarah padanan.

Storan objek boleh menggunakannya untuk menyimpan metadata atau serpihan popular dalam cache. Kunci cache hendaklah mengandungi versi objek dan kedudukan serpihan bagi mengelakkan pembacaan kandungan lama selepas penulisan tindanan.

## Penggunaan

Kod lengkap yang boleh dijalankan terdapat di [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Nilai yang akan dialih keluar boleh dibaca sebelum penyingkiran
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Menyingkir key={key} val={val}");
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

  // Tulis satu entri lagi untuk mencetuskan penyingkiran
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parameter saiz

`size` dalam `set` menunjukkan bilangan bait yang digunakan oleh nilai itu sendiri. Cache secara automatik menambah kos tetap `ENTRY_OVERHEAD` (96 bait) untuk setiap rekod dan memasukkannya ke dalam bajet.

Rekod tunggal tidak akan ditulis jika jumlah saiznya termasuk kos melebihi bajet. Jika kunci tersebut sudah wujud

Belanjawan hanya mengehadkan jumlah keseluruhan catatan entri. Ruang tereservis kontena, jadual statistik dan peruntukan heap yang tidak diisytiharkan akan mempengaruhi penggunaan memori sebenar. Apabila mengecache objek besar, caj boleh dikira mengikut serpihan untuk mengelakkan panjang yang melebihi julat `u32` dipotong.

## Panggilan balik penyingkiran

`OnRm` dicetuskan sebelum pemadaman atau penyingkiran, dan nilai yang akan dialih keluar boleh dibaca melalui `cache.peek(key)`. Panggilan balik hanya menerima rujukan cache baca sahaja dan tidak boleh mengubah keadaan cache. Penulisan timbal yang masih muat tidak mencetuskan panggilan balik.

Apabila panggilan balik tidak diperlukan, gunakan `Lhd::new(max)`. Panggilan balik lalai `NoOnRm` tidak menghasilkan tindakan tambahan.

## Antara muka

- `Lhd::new(max)`: Mencipta cache dengan belanjawan bait yang ditetapkan.
- `Lhd::with_on_rm(max, on_rm)`: Mencipta cache dengan panggilan balik pemadaman.
- `get(&mut self, key)`: Membaca nilai dan mengemas kini statistik padanan.
- `peek(&self, key)`: Membaca nilai, tanpa mengemas kini statistik padanan.
- `set(&mut self, key, val, size)`: Menulis atau mengemas kini entri; penyingkiran berlaku jika belanjawan dilebihi.
- `rm(&mut self, key)`: Memadam mengikut kunci.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Melihat atau melaraskan belanjawan bait secara dinamik (pengurangan saiz akan mencetuskan penyingkiran LHD serta-merta dan memicu `OnRm`), serta melihat bilangan entri dan sama ada cache kosong.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Pensampelan memori terbiar merentas platform (Linux menggabungkan cgroup v2 dan `/proc/meminfo`, macOS membaca `host_statistics64`) serta pengawal pelarasan saiz adaptif yang mempunyai pengehad atas dan bawah, pembahagian seragam mengikut serpihan, dan penstabilan histeresis.
- `SizeLru`: Antara muka cache umum; `Lhd` dan `NoCache` telah mengimplementasikannya.
- `NoCache`: Cache operasi kosong; boleh digunakan untuk memadamkan cache dalam kod generik atau sebagai garis dasar.
- `ENTRY_OVERHEAD`: Pemalar kos tetap bagi setiap rekod.

## Reka bentuk

- Meta data panas dan muatan sejuk diasingkan. Semasa penyingkiran pensampelan, hanya tatasusunan metadata bersaiz 16 bait per entri yang diimbas, mengurangkan kegagalan baris cache.
- Indeks membungkus hash 32 bit dan slot 32 bit ke dalam satu `u64`; kunci hanya disimpan dalam muatan untuk mengelakkan pengklonan berulang. Penerokaan linear digabungkan dengan pemadaman anjak ke belakang, tiada penimbunan mayat.
- Beban menyimpan nilai hash bagi kunci; semasa pengeluaran dan pengindahan item hujung, tiada keperluan untuk menyalin semula laluan objek.
- Permulaan sejuk berkongsi jadual ketumpatan baca-aja. Setiap kategori usia memperuntukkan array tampungan, pengeluaran, dan ketumpatan mengikut keperluan. Peluruhan berkala hanya memproses kategori yang diaktifkan.
- Kechap kecil menelusuri calon, kechap besar mengambil sampel rawak, dengan pembandingan maksimum 256 item. Henti boleh dilakukan sebaik sahaja ketumpatan sifar ditemui. Semasa meluaskan item sedia ada, alihkannya keluar daripada set calon dahulu supaya tidak dikeluarkan serta-merta.

## Kompleksiti

Apabila taburan hash sekata dan panjang kunci tetap, masa jangkaan untuk pertanyaan dan pemadaman ialah O(1). Satu penulisan yang mengeluarkan e item mempunyai masa amorti jangkaan O(1 + e). Kunci panjang turut memerlukan kos penghashan dan perbandingan, manakala callback, pemusnahan, dan kemas kini statistik berkala juga mempengaruhi latensi setiap operasi.

Array berseambung dan indeks menduduki ruang yang seimbang dengan bilangan item puncak sejarah, dan keupayaan dikekalkan selepas pemadaman. Setiap array statistik menduduki 16 KiB, dan jumlah setiap instansi ialah 672 KiB apabila semua diaktifkan.

Bergantung pada [fastrand](https://crates.io/crates/fastrand) untuk pengambilan sampel, dan [ihash](https://crates.io/crates/ihash) untuk pengiraan hash.

## Latar Belakang

Pada tahun 1966, László Bélády mengemukakan strategi pengeluaran kechap optimum MIN/OPT: mengeluarkan item yang diakses paling lewat pada masa hadapan. Strategi ini memerlukan pengetahuan akan permintaan masa depan dan tidak boleh dilaksanakan secara langsung.

Pada tahun 2018, Nathan Beckmann dan rakan-rakannya menerbitkan [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) di NSDI, yang memodelkan pengeluaran kechap sebagai masalah pengoptimuman untuk memaksimumkan bilangan tampungan di bawah memori tetap, menggunakan akses sejarah untuk menganggarkan bilangan tampungan jangkaan, kemudian dibahagikan dengan saiz item untuk memperoleh ketumpatan tampungan, dan berdasarkan itu memilih objek pengeluaran.
