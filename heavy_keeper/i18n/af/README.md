# heavy_keeper

'n Vast-geheue-hotspotsleutelvolger vir `no_std`-omgewings, wat die HeavyKeeper-eksponensiële-ervalalgoritme implementeer.

Stoor vingerafdrukke en tellinge in 'n SoA-baklys met vaste grootte, in samewerking met 'n begrensde minimumheap om Top-K te handhaaf; koue sleutels word met nul-heap-toewysing geskryf.

Ondersteun versnelling van massaverval en massaskatting deur [fearless_simd](https://crates.io/crates/fearless_simd); hashberekening gebruik [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Kenmerke

- Vaste geheuebesetting: Die baklys stoor `fp_li` en `count_li` afsonderlik; die lys se kapasiteit en Top-K-slote word tydens skepping vasgestel
- Eksponensiële verval: Gebruik tydens kompilasie 'n vastepunt-tabelopsoek om vervalwaarskynlikhede te bereken; ingeboude deterministiese `xorshift64*`-pseudo-willekeurige bron, geen dryfpuntberekeninge tydens uitvoering nie
- Nul-toewysing vir koue sleutels: Ken slegs kopieë van sleutelbytes toe wanneer 'n sleutel die begrensde minimumheap betree of daarin vervang word
- Draagbare vektorisering: Voer massale halfwaardetyd-erval en massafrekwensieskatting uit deur middel van `fearless_simd`; skakel outomaties oor na 'n skalêre implementering wanneer `std` deaktiveer is
- Geen onveilige kode nie: Volledig in veilige Rust geskryf; parameterwaardes by uitsonderingsgrense word outomaties afgebaken, en geen paniek word veroorsaak nie

## Gebruiksdemonstrasie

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

  // Gee die vaste lyskapasiteit, heap-drempelwaarde en skatting vir 'n enkele sleutel uit
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Skat 'n groep vooraf berekende hasse in massa
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Gee hotspotsleutels in dalende tellingvolgorde uit
  println!("top_li        : {:?}", tracker.top_li());

  // Veral alles met die halwe en maak skoon vir hergebruik
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Koppelvlakopsomming

- `HeavyKeeper::new(k, width, depth)`: Skep 'n volger met die gespesifiseerde Top-K-limiet, bakbreedte en aantal rye; breedte en aantal rye word outomaties afgebaken, en breedte word opwaarts afgerond tot 'n mag van twee
- `HeavyKeeper::with_k(k)`: Skep 'n volger met die verstek-L1-blykonfigurasie
- `record(key)`: Bereken die hash en registreer een voorkoms van die sleutel; gee die huidige geskatte frekwensie terug
- `record_with_hash(hash, key)`: Gebruik 'n vooraf berekende hash om die sleutel se voorkoms te registreer; verkry slegs toegang tot die minimumheap indien die sleutel moontlik Top-K kan betree
- `record_hash(hash)`: Werk slegs die baklys se telling by sonder om die Top-K-heap aan te raak
- `estimate(key)`: Gee die sleutel se huidige geskatte frekwensie terug
- `estimate_hash(hash)`: Gee die geskatte frekwensie volgens die vooraf berekende hash terug
- `estimate_batch(hash_li, out)`: Voer vektoriseerde massaskatting uit van hashfrekwensies binne die gemeenskaplike voorvoegselbereik
- `decay_all()`: Gebruik `fearless_simd` om al die baktellinge en Top-K-tellinge met een na regs te verskuif (halwe), en verwyder items wat tot nul gereduseer is
- `decay_all_scalar()`: 'n Skalêre verwysingsimplementering van die algehele halfwaardetyd-erval, gebruik vir vergelykingsverifikasie
- `top_li()`: Gee 'n sny van hotspotsleutels en hul tellinge terug, gerangskik in dalende volgorde volgens geskatte frekwensie
- `min_top_count()`: Gee die kleinste telling van die vol minimumheap terug; indien die heap nie vol is nie of die limiet nul is, word nul teruggegee
- `clear()`: Maak die baklys, Top-K en die toestand van die willekeurige bron skoon
- `memory_bytes()`: Gee die vaste kapasiteit in bytes van die baklys en Top-K-slote terug, sonder die veranderlike lengte-bytes van reeds toegewysde hotspotsleutels
