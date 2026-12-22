# s3fifo

S3-FIFO vienpavediena atmiņas kešatmiņa, kas tiek uzskaitīta pēc baitu svara un ir izturīga pret skenēšanas piesārņojumu.

Pamatojoties uz S3-FIFO trīs rindu struktūru (small rinda absorbē vienreizēju secīgu skenēšanu, main rinda saglabā augstas frekvences populāros ierakstus, ghost rinda reģistrē no small izraidīto kopsavilkumus, lai atkārtotas piekļuves gadījumā nodrošinātu tiešu paaugstināšanu), rakstīšanas un izraidīšanas laikā stingri uztur kopējo baitu aizņēmumu nepārsniedzot limitu. Iekšēji izmanto vienreizēju hasha indeksu, invazīvu divvirzienu rindu un slota atkārtotu izmantošanu, izvairoties no atslēgu klonēšanas un atkārtotas hasha aprēķināšanas karstajos ceļos.

## Lietošanas piemērs

```rust
use s3fifo::S3Fifo;

fn main() {
  // Izveidot kešatmiņu ar 1000 baitu limitu (small rinda aptuveni 100 baiti, main rinda aptuveni 900 baiti).
  let mut cache = S3Fifo::new(1000);

  // Ierakstīt populāro ierakstu un ar get palielināt piekļuves biežumu.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek tikai nolasa vērtību un nepalielina piekļuves biežumu.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Vienreizēja secīga skenēšana aizpilda small rindu un neizraida populāros ierakstus no main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Darbības laikā samazināt budžetu; pārsniegtā daļa tiks nekavējoties izraidīta atbilstoši politikai.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Aktīvi dzēst ierakstus un iztīrīt kešatmiņu.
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

## Saskarnes apraksts

- `S3Fifo::new`: izveido kešatmiņas instanci ar norādīto maksimālo baitu budžetu (minimālā robeža ir 1 baits).
- `max_byte` un `used_byte`: vaicā pašreizējo budžeta maksimumu un aizņemto baitu skaitu.
- `len` un `is_empty`: vaicā pašreizējo dzīvo ierakstu skaitu un pārbauda, vai kešatmiņa ir tukša.
- `set_max_byte`: dinamiski pielāgo baitu budžetu un nekavējoties izraida pārsniegtos ierakstus.
- `get` un `peek`: nolasa kešatmiņas vērtību; `get` palielina biežuma skaitītāju, `peek` nemaina izraidīšanas stāvokli.
- `insert`: ieraksta vai pārraksta ierakstu ar norādīto `weight_byte`; ja atsevišķs ieraksts pārsniedz limitu, dzēš veco atslēgu un atgriež `false`.
- `remove` un `clear`: noņem norādīto atslēgu un atbrīvo baitu uzskaiti vai iztīra visus ierakstus un ghost ierakstus.

## Atkarības

- [ihash](https://crates.io/crates/ihash)
