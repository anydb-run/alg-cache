# s3fifo

’n Enkeldraad-geheuekas met S3-FIFO wat skanderingsbesoedeling weerstaan en volgens greepgewig gefaktureer word.

Gebaseer op S3-FIFO se driekoelestruktuur (die small-koeël absorbeer eenmalige opeenvolgende skanderings, die main-koeël behou hoëfrekwensie-hotspot-items, en die ghost-koeël teken opsommings aan van items wat uit small verwyder is om direkte bevordering by herbesoek moontlik te maak), word die totale greepverbruik tydens skryf en verwydering streng onder die limiet gehou. Intern word ’n enkele hasjindeks, ’n intrusiewe dubbelrigtingkoeël en hergebruik van gleuwe gebruik om sleutelklonering en herhaalde hasjberekeninge op die warm pad te vermy.

## Gebruiksvoorbeeld

```rust
use s3fifo::S3Fifo;

fn main() {
  // Skep ’n kas met ’n maksimum van 1000 grepe (small-koeël ongeveer 100 grepe, main-koeël ongeveer 900 grepe).
  let mut cache = S3Fifo::new(1000);

  // Skryf hotspot-items en verhoog die toegangsfrekwensie deur get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek lees slegs die waarde en verhoog nie die toegangsfrekwensie nie.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // ’n Enkele opeenvolgende skandering vul die small-koeël en verwyder nie hotspot-items in main nie.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Verklein die begroting tydens uitvoering; die oorskot word onmiddellik volgens die beleid verwyder.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Verwyder items aktief en maak die kas leeg.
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

## Koppelvlakbeskrywing

- `S3Fifo::new`: Skep ’n kasinstansie met die gespesifiseerde maksimum greepbegroting (ondergrens 1 greep).
- `max_byte` en `used_byte`: Vra die huidige begrotinglimiet en die aantal gebruikte grepe na.
- `len` en `is_empty`: Vra die huidige aantal lewendige items en of dit leeg is na.
- `set_max_byte`: Pas die greepbegroting dinamies aan en verwyder onmiddellik items wat die limiet oorskry.
- `get` en `peek`: Lees die kaswaarde; `get` verhoog die frekwensietelling, terwyl `peek` nie die verwyderingstoestand verander nie.
- `insert`: Skryf of oorskryf ’n item volgens die eksplisiete `weight_byte`; as ’n enkele item die limiet oorskry, word die ou sleutel verwyder en `false` teruggegee.
- `remove` en `clear`: Verwyder die gespesifiseerde sleutel en gee die grepetelling vry, of maak alle items en ghost-rekords leeg.

## Afhanklikhede

- [ihash](https://crates.io/crates/ihash)
