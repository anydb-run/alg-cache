# s3fifo

Kasheya bîrê ya yek-têl a S3-FIFO ya li hemberî pîşandina skanê parastî, ku li gorî giraniya baytan lêkêşê dike.

Li ser bingeha avahiya sê-rêzî ya S3-FIFO (rêza small skanên rêzî yên carekê dide berdana xwe, rêza main hêmanên germ ên bi frekansa bilind diparêze, rêza ghost jî kurtasên ji small derxistî tomar dike da ku ji bo dîsa têgihîştinê rasterast bilindkirinê pêk bîne), di dema nivîsandin û derxistinê de bi hişkkarî diparêze ku giştîya baytên bikaranînê ji sînor dernekeve. Di hundirê xwe de nîşanderê hashê yê carekê, rêza dualî ya navxweyî û ji nû ve bikaranîna slotan bi kar tîne, da ku li ser rêya germ klona mifteyan û hesabkirinên hashê yên dubare neyên kirin.

## Mînaka bikaranînê

```rust
use s3fifo::S3Fifo;

fn main() {
  // Kasheyek bi sînorê herî zêde 1000 baytan çêke (rêza small nêzîkî 100 bayt, rêza main nêzîkî 900 bayt).
  let mut cache = S3Fifo::new(1000);

  // Hêmanên germ binivîse û bi get frekansa têgihîştinê bilind bike.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek tenê nirxê dixwîne û frekansa têgihîştinê zêde nake.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Skaneke rêzî ya carekê rêza small tijî dike, lê hêmanên germ ên di main de dernakeve.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Di dema xebitandinê de budçeyê biçûkkirî kêm bike; beşa zêde yekser li gorî stratejiyê tê derxistin.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Hêmanan bi awayekî çalak jê bibe û kasheyê vala bike.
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

## Şîroveya navgînan

- `S3Fifo::new`: Nimûneyeke kasheyê bi budçeya herî zêde ya baytan çêke (sînorê jêrîn 1 bayt e).
- `max_byte` û `used_byte`: Sînorê herî zêde yê budçeyê û hejmara baytên niha bikarhatî bipirsin.
- `len` û `is_empty`: Hejmara hêmanên niha mayî û rewşa valabûnê bipirsin.
- `set_max_byte`: Budçeya baytan bi awayekî dînamîk biguherîne û yekser hêmanên ji sînor derbasbûyî derxe.
- `get` û `peek`: Nirxê kasheyê bixwînin; `get` jimartina frekansê zêde dike, `peek` jî rewşa derxistinê naguherîne.
- `insert`: Hêmanek bi `weight_byte`-ya eşkere binivîse an biguherîne; heke yek hêman ji sînor derbas bibe, mifteya kevn jê bibe û `false` vegerîne.
- `remove` û `clear`: Mifteya diyarkirî jê bibe û jimartina baytan vala bike, an hemû hêman û tomarên ghost vala bike.

## Girêdayîbûn

- [ihash](https://crates.io/crates/ihash)
