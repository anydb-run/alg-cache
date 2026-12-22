# s3fifo

Cache memori satu benang S3-FIFO tahan pencemaran imbasan yang dicaj mengikut berat bait.

Berdasarkan struktur tiga baris gilir S3-FIFO (baris gilir small menyerap imbasan berurutan sekali sahaja, baris gilir main mengekalkan entri titik panas berfrekuensi tinggi, baris gilir ghost merekod ringkasan yang diusir daripada small untuk membolehkan kenaikan terus semasa akses semula), jumlah penggunaan bait dikekalkan dengan ketat tidak melebihi had semasa penulisan dan pengusiran. Dalaman menggunakan indeks cincang sekali, baris gilir dua hala intrusif dan penggunaan semula slot, mengelakkan pengklonan kunci dan pengiraan cincang berulang pada laluan titik panas.

## Contoh penggunaan

```rust
use s3fifo::S3Fifo;

fn main() {
  // Cipta cache dengan had atas 1000 bait (baris gilir small kira-kira 100 bait, baris gilir main kira-kira 900 bait).
  let mut cache = S3Fifo::new(1000);

  // Tulis entri titik panas dan tingkatkan kekerapan akses melalui get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek hanya membaca nilai, tidak meningkatkan kekerapan akses.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Imbasan berurutan sekali sahaja mengisi baris gilir small, tidak mengusir entri titik panas dalam main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Kecilkan bajet semasa runtime, bahagian yang melebihi akan diusir serta-merta mengikut dasar.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Padam entri secara aktif dan kosongkan cache.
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

## Penerangan antara muka

- `S3Fifo::new`: Cipta instans cache dengan bajet bait maksimum yang ditentukan (had bawah 1 bait).
- `max_byte` dan `used_byte`: Semak had atas bajet semasa dan bilangan bait yang digunakan.
- `len` dan `is_empty`: Semak bilangan entri hidup semasa dan status kekosongan.
- `set_max_byte`: Laraskan bajet bait secara dinamik dan usir entri berlebihan serta-merta.
- `get` dan `peek`: Baca nilai cache; `get` akan menambah kiraan kekerapan, `peek` tidak mengubah status pengusiran.
- `insert`: Tulis atau timpa entri mengikut `weight_byte` yang dinyatakan secara eksplisit; apabila satu entri melebihi had, padam kunci lama dan pulangkan `false`.
- `remove` dan `clear`: Buang kunci yang ditentukan dan lepaskan kiraan bait, atau kosongkan semua entri dan rekod ghost.

## Kebergantungan

- [ihash](https://crates.io/crates/ihash)
