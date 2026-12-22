# s3fifo

Einþræðis minnispuffur á S3-FIFO-grunní, áæfaður eftir byttuþyngd, sem stendur gegn skönnunarmengun.

Byggir á S3-FIFO þriggja-röðum uppbyggingu (small-röðin sýnir einu sinni fram komnar raðskönnunir, main-röðin varðveitir heita liði með mikilli tíðni og ghost-röðin skráir samantektir liða fjarlægðra úr small til að auðvelda beina lyftingu við endurkomna aðgang). Við skrif og fjarlægingu er áhaldarlega haldið innan heildarbyttumarka. Innan við eru notuð einu skipti háshtölunarvísun, innvaxin tvíhliða röð og endurnýting staða, til að forðast lyklaafritun og endurteknar háshtölunareikningar á heitu leiðum.

## Dæmi um notkun

```rust
use s3fifo::S3Fifo;

fn main() {
  // Búðu til minnispuff með hámarki 1000 bytta (small-röðin um 100 byttur, main-röðin um 900 byttur).
  let mut cache = S3Fifo::new(1000);

  // Skrefaðu heita liði og aukið aðgangstíðni með get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek les aðeins gildið og eykur ekki aðgangstíðni.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Ein raðskönnun fyllir small-röðina án þess að fjarlægja heita liði úr main-röðinni.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Minnkaðu byttufjárhagsáætlunina á keyrslutíma; allt sem fer yfir mörkin verður fjarlægt samstundis samkvæmt stefnunni.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Eyddu liðum með vilja og tæmdu minnispuffinn.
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

## Lýsing á viðmótum

- `S3Fifo::new`: Býr til minnispuff með tilteknum hámarksbyttufjárhagsáætlun (lágmark 1 bytta).
- `max_byte` og `used_byte`: Fyrirspurnir um núverandi hámarksfjárhagsáætlun og fjölda notaðra bytta.
- `len` og `is_empty`: Fyrirspurnir um fjölda lifandi liða og hvort puffurinn sé tómur.
- `set_max_byte`: Stillir byttufjárhagsáætlunina á dynamískan hátt og fjarlægir samstundis liði sem fara yfir mörkin.
- `get` og `peek`: Lesa gildi úr minnispuffinum; `get` eykur tíðnitöluna en `peek` breytir ekki fjarlægingarstöðu.
- `insert`: Skrefa eða yfirskrifa lið með tiltekinni `weight_byte`; ef einn liður fer yfir hámarkið er gamli lykillinn eyddur og `false` skilað.
- `remove` og `clear`: Fjarlægja tiltekinn lykil og losa samsvarandi byttutölu, eða eyða öllum liðum og ghost-skráningum.

## Fyrirframskilyrði

- [ihash](https://crates.io/crates/ihash)
