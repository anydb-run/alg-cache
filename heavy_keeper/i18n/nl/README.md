# heavy_keeper

Een hot-key-tracker voor resident geheugen in `no_std`-omgevingen, die het HeavyKeeper-exponentieel-vervalalgoritme implementeert.

Fingerprints en tellingen worden opgeslagen in een SoA-buckettabel met vaste grootte, in combinatie met een begrensd min-heap voor Top-K-onderhoud; het schrijven van koude sleutels vereist nul heap-allocaties.

Ondersteunt versneling van batch-verval en batch-schatting via [fearless_simd](https://crates.io/crates/fearless_simd); hashberekening via [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Functies

- Vast geheugengebruik: de buckettabel slaat `fp_li` en `count_li` gescheiden op; tabelcapaciteit en Top-K-slots worden vastgesteld bij aanmaak
- Exponentieel verval: de vervalwaarschijnlijkheid wordt berekend met een compile-tijd vaste-punt-nachslagtabel; ingebouwde deterministische `xorshift64*` pseudo-willekeurigheidsbron; geen zwevende-koma-bewerkingen tijdens runtime
- Koude sleutels met nul allocaties: alleen bij het binnenkomen of vervangen in de begrensd min-heap wordt een kopie van de sleutelbytes toegewezen
- Portabele vectorisatie: batch-halveringsverval en batch-frequentieschatting via `fearless_simd`; automatische terugval naar de scalar-implementatie wanneer `std` is uitgeschakeld
- Geen onveilige code: geschreven in puur safe Rust, parameters op uitzonderingsgrenzen worden automatisch geklem, geen panics opgewekt

## Gebruiksdemonstratie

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

  // Vast tabelcapaciteit, heap-drempel en inschatting van een enkele sleutel weergeven
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Batch-schatting van een reeks vooraf berekende hashes
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Hot keys in dalende volgorde van telling weergeven
  println!("top_li        : {:?}", tracker.top_li());

  // Halveringsverval toepassen en wissen voor hergebruik
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## API-referentie

- `HeavyKeeper::new(k, width, depth)`: maakt een tracker aan met opgegeven Top-K-limit, bucket-breedte en aantal rijen; breedte en aantal rijen worden automatisch geklem, breedte wordt omhoog afgerond tot een macht van twee
- `HeavyKeeper::with_k(k)`: maakt een tracker aan met de standaard L1-residente configuratie
- `record(key)`: berekent de hash en registreert één voorkomen van de sleutel; geeft de geschatte huidige frequentie terug
- `record_with_hash(hash, key)`: registreert een sleutelvoorkomen met een vooraf berekende hash; de min-heap wordt alleen geraakt als de sleutel mogelijk in de Top-K komt
- `record_hash(hash)`: werkt alleen de buckettabeltellingen bij, raakt de Top-K-heap niet aan
- `estimate(key)`: geeft de geschatte huidige frequentie van de sleutel terug
- `estimate_hash(hash)`: geeft de geschatte frequentie terug op basis van een vooraf berekende hash
- `estimate_batch(hash_li, out)`: vectoriseerde batch-schatting van hash-frequenties binnen het bereik van een gemeenschappelijk voorvoegsel
- `decay_all()`: halveert via `fearless_simd` alle bucket- en Top-K
- `decay_all_scalar()`: Algemene halfverval van de scalair-referentie-implementatie, gebruikt voor vergelijkende verificatie
- `top_li()`: Geeft een slice van hotkeys terug, gesorteerd op afnemende geschatte frequentie, met de bijbehorende tellingen
- `min_top_count()`: Geeft de laagste telling van de volledige minheap terug; als de heap niet volledig is of de bovenlimiet nul is, wordt nul teruggegeven
- `clear()`: Wist de bucket-tabel, de Top-K en de status van de willekeurige bron
- `memory_bytes()`: Geeft de vaste bytecapaciteit van de bucket-tabel en Top-K-slots terug, exclusief de variabel-lange byte-inhoud van gereserveerde hotkeys
