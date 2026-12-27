# heavy_keeper

Penjejak kunci hot memori menetap bagi persekitaran `no_std`, melaksanakan algoritma peluruhan eksponen HeavyKeeper.

Menyimpan fingerprint dan kiraan dalam jadual bucket SoA bersaiz tetap, dipadankan dengan timpanan minimum berbatas untuk mengurus Top-K; penulisan kunci sejuk tiada peruntukan timpanan.

Menyokong pecutan peluruhan batch dan anggaran batch melalui [fearless_simd](https://crates.io/crates/fearless_simd); pengiraan hash menggunakan [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Ciri-ciri

- Jumlah memori tetap: jadual bucket disimpan secara berasingan mengikut `fp_li` dan `count_li`; kapasiti jadual dan slot Top-K ditentukan semasa penciptaan
- Peluruhan eksponen: kebarangkalian peluruhan dikira melalui rujukan jadual titik-tetap pada waktu penyusunan; sumber pseudo-rawak `xorshift64*` berkepastian terbina; tiada pengiraan titik apung pada waktu larian
- Kunci sejuk sifar peruntukan: hanya memperuntukkan salinan bait kunci apabila kunci masuk atau menggantikan dalam timpanan minimum berbatas
- Vektorisasi berportabiliti: melaksanakan peluruhan separuh hayat batch dan anggaran frekuensi batch melalui `fearless_simd`; automatik kembali ke pelaksanaan skalar apabila `std` dimatikan
- Tiada kod tidak selamat: ditulis sepenuhnya dalam Rust selamat; parameter sempadan luar biasa di-klamp automatik; tidak mencetuskan panik

## Demonstrasi Penggunaan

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

  // Cetak kapasiti jadual tetap, ambang timpanan dan nilai anggaran kunci tunggal
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Anggaran batch bagi sekumpulan hash prakehitung
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Cetak kunci hot mengikut nilai kiraan menurun
  println!("top_li        : {:?}", tracker.top_li());

  // Peluruhan separuh hayat keseluruhan dan kosongkan untuk penggunaan semula
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Penerangan Antara Muka

- `HeavyKeeper::new(k, width, depth)`: cipta penjejak dengan had atas Top-K, lebar bucket dan bilangan baris yang ditetapkan; lebar dan bilangan baris di-klamp automatik, lebar dibundarkan ke atas kepada kuasa dua
- `HeavyKeeper::with_k(k)`: cipta penjejak menggunakan konfigurasi pendudukan L1 lalai
- `record(key)`: kira hash dan rekod satu kemunculan kunci; return frekuensi anggaran semasa
- `record_with_hash(hash, key)`: rekod kemunculan kunci menggunakan hash prakehitung; akses timpanan minimum hanya apabila berkeungkinan masuk Top-K
- `record_hash(hash)`: kemas kini kiraan jadual bucket sahaja; tidak menyentuh timpanan Top-K
- `estimate(key)`: return frekuensi anggaran semasa untuk kunci berkenaan
- `estimate_hash(hash)`: return frekuensi anggaran mengikut hash prakehitung
- `estimate_batch(hash_li, out)`: anggaran frekuensi hash batch tervektor dalam julat prefiks umum
- `decay_all()`: gunakan `fearless_simd` untuk anjak kanan dan separuhkan kiraan bucket serta kiraan Top-K secara keseluruhan, kemudian buang entri yang menjadi sifar
- `decay_all_scalar()`: pelaksanaan rujukan skalar bagi peluruhan separuh hayat keseluruhan, untuk verifikasi perbandingan
- `top_li()`: return slais kunci hot dan kiraan yang disusun mengikut frekuensi anggaran menurun
- `min_top_count()`: return kiraan terkecil timpanan minimum yang sudah penuh; return sifar jika belum penuh atau had atas adalah sifar
- `clear()`: kosongkan jadual bucket, Top-K dan keadaan sumber rawak
- `memory_bytes()`: return kapasiti bait tetap jadual bucket dan slot Top-K; tidak termasuk kandungan bait panjang berubah kunci hot yang dikekalkan
