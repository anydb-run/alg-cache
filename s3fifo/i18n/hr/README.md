# s3fifo

S3-FIFO jednonitna memorijska predmemorija otporna na zagađenje skeniranjem, naplaćena prema težini u bajtovima.

Temelji se na tročlanoj rednoj strukturi S3-FIFO (red small upija jednokratna sekvencijalna skeniranja, red main zadržava često pristupane popularne stavke, a red ghost bilježi sažetke stavki izbačenih iz reda small radi izravnog unapređenja pri ponovnom pristupu). Pri upisu i izbacivanju strogo se osigurava da ukupna zauzetost u bajtovima ne prekorači ograničenje. Interno koristi jednokratno hashiranje za indeksiranje, invazivni dvostruko povezani red i ponovnu uporabu utora, čime se na kritičnim putanjama izbjegava kloniranje ključeva i ponovljeno izračunavanje hashova.

## Primjer uporabe

```rust
use s3fifo::S3Fifo;

fn main() {
  // Stvara predmemoriju s gornjom granicom od 1000 bajtova (red small zauzima približno 100 bajtova, a red main približno 900 bajtova).
  let mut cache = S3Fifo::new(1000);

  // Upisuje popularne stavke i povećava učestalost pristupa putem get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek samo čita vrijednost i ne povećava učestalost pristupa.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Jednokratno sekvencijalno skeniranje popunjava red small, ali ne izbacuje popularne stavke iz reda main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Tijekom rada smanjuje dodijeljeni budžet; dio koji ga prekoračuje odmah se izbacuje prema politici.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Ručno briše stavke i ispraznjava predmemoriju.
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

## Opis sučelja

- `S3Fifo::new`: Stvara instancu predmemorije s zadanom maksimalnom budžetom u bajtovima (donja granica iznosi 1 bajt).
- `max_byte` i `used_byte`: Vraćaju trenutačnu gornju granicu budžeta odnosno broj zauzetih bajtova.
- `len` i `is_empty`: Vraćaju trenutačan broj živih stavki odnosno status praznosti.
- `set_max_byte`: Dinamički prilagođava budžet u bajtovima i odmah izbacuje stavke koje ga prekoračuju.
- `get` i `peek`: Čitaju vrijednost iz predmemorije; `get` povećava brojač učestalosti, a `peek` ne mijenja stanje izbacivanja.
- `insert`: Upisuje ili nadopisuje stavku s zadanom `weight_byte`; ako pojedinačna stavka prekorači ograničenje, briše stari ključ i vraća `false`.
- `remove` i `clear`: Brišu navedeni ključ i oslobađaju pripadajući broj bajtova, ili brišu sve stavke i zapise iz reda ghost.

## Ovisnosti

- [ihash](https://crates.io/crates/ihash)
