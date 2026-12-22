# s3fifo

Enonitni pomnilniški predpomnilnik S3-FIFO z obračunavanjem po uteži bajtov in odpornostjo proti onesnaženju s pregledi.

Temelji na trivrstični strukturi S3-FIFO (vrstica small vsrka enkratne zaporedne preglede, vrstica main hrani pogosto dostopane vroče vnose, vrstica ghost beleži povzetke izločenih iz small za neposredno napredovanje ob ponovnem dostopu), pri zapisovanju in izločanju strogo ohranja skupno zasedenost bajtov pod mejo. Notranjost uporablja enkratno hashno indeksiranje, vpenjalni dvosmerni seznam in ponovno uporabo rež, s čimer se na vroči poti izogne kloniranju ključev in ponovnim izračunom hasha.

## Primer uporabe

```rust
use s3fifo::S3Fifo;

fn main() {
  // Ustvari predpomnilnik z zgornjo mejo 1000 bajtov (vrstica small približno 100 bajtov, vrstica main približno 900 bajtov).
  let mut cache = S3Fifo::new(1000);

  // Vpiši vroče vnose in z get povečaj pogostost dostopa.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek samo prebere vrednost in ne poveča pogostosti dostopa.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Enkratni zaporedni pregled napolni vrstico small in ne izloči vročih vnosov iz main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Med izvajanjem zmanjšaj proračun; presežek se takoj izloči po pravilniku.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Aktivno izbriši vnose in počisti predpomnilnik.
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

## Opis vmesnika

- `S3Fifo::new`: Ustvari instanco predpomnilnika z določenim največjim proračunom v bajtih (spodnja meja je 1 bajt).
- `max_byte` in `used_byte`: Pridobita trenutno zgornjo mejo proračuna in število zasedenih bajtov.
- `len` in `is_empty`: Pridobita trenutno število živečih vnosov in stanje praznosti.
- `set_max_byte`: Dinamično prilagodi proračun v bajtih in takoj izloči vnose, ki ga presegajo.
- `get` in `peek`: Bereta vrednost iz predpomnilnika; `get` poveča števec pogostosti, `peek` pa ne spremeni stanja izločanja.
- `insert`: Vpiše ali prepiše vnos z eksplicitnim `weight_byte`; če posamezni vnos preseže mejo, izbriše stari ključ in vrne `false`.
- `remove` in `clear`: Odstranita določeni ključ in sprostita štetje bajtov oziroma počistita vse vnose in zapise ghost.

## Odvisnosti

- [ihash](https://crates.io/crates/ihash)
