# wsieve

SIEVE kendutze algoritmoan (NSDI 2024) oinarritutako trinko muga-bikoitzeko (sarrera-kopurua eta pisu totala) truke-biblioteka; `no_std` eta `alloc` onartzen ditu.

Barnealdean slotu-zenbaketa bakarra erabiltzen du giltzak, balioak, pisuak, sarbide-markak eta ilara-estekak gordetzeko, [hashbrown](https://crates.io/crates/hashbrown)-en `HashTable<u32>` eta [ihash](https://crates.io/crates/ihash)-en `IHasher` erabiliz slotuak indizeatzeko. Giltza bakoitza behin bakarrik gordetzen da; irakurketa bat gertatzen denean `visited` ezarri besterik ez da egiten, zerrenda-estekako nodoa ez da mugitzen; kendutze-kurtsorea `hand` zahen muturretik berrieneko muturreraino eskaneatzen du, sarbidea izan gabeko sarrerentzat bigarren aukera emanez.

## Errendimendu-ebaluazioa

Ebaluazio-ingurunea Apple M2 Max da, `bench` konfigurazio-fitxategia erabiliz (erlazionamendu-osagarria gaitzean optimizatua); Zipf banaketan (giltza-espazioa truke-katetasunetik zortziz bikoitia, 200.000 operazio) oinarri-berreko hash-taula duten bikoitilikota zerrendako LRUarekin konparatzen da.

- Katetasuna 4096, pisu-muga maximoa 16384:
  - `wsieve`: 11.84 ns/operazio (84.45 Mops/s), huts-tasa %23.39
  - LRU: 11.84 ns/operazio (84.44 Mops/s), huts-tasa %26.88
  - Denbora-eratza: 1.00 aldiz, huts-tasa 3.49 puntu-perzentuz jaitsi
- Katetasuna 16384, pisu-muga maximoa 65536:
  - `wsieve`: 11.68 ns/operazio (85.62 Mops/s), huts-tasa %24.42
  - LRU: 12.36 ns/operazio (80.90 Mops/s), huts-tasa %25.40
  - Azelerazio-eratza: 1.06 aldiz, huts-tasa 0.98 puntu-perzentuz jaitsi

## Ezaugarriak

- `len() <= max_entry()` eta `weight() <= max_weight()` bikoitiko inbiantzia zorrozki mantentzen du
- Eraikitzean zero-mugak eta `u32::MAX`-eko sarrera-muga gainditzea ez dira onartzen; idatzi edo eguneratzean `max_weight` gainditzen duen pisua ez da onartzen, eta huts egitean ez da truke-egoera aldatzen
- Burutzera-bidean ez da zerrenda erantolatzen, ez da pilako kudeketa gehigarri egiten; giltza maileguarekin kontsultak onartzen ditu
- `insert_on_evict` itzul-erantzun idazketa-interfazea eskaintzen du, kendutze maiztasun handiko bidean `Vec` kudeketak saihesten dituena
- Pisu nuluko sarrerak onartzen ditu, oraindik sarrera-mugaren mende direlarik
- Askatutako slotuen zerrenda bikoitiaren bidez memoria berrerabiltzen du; `shrink_to_fit`-ek muturreko huts.slotuak berreskura ditzake eta indizea konpresatu
- Rust seguru garbia, `unsafe` zeri

## Erabilera-erakuskizuna

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1 sarbidea adierazten da; kendutze-eskanearan bigarren aukera gordetzen zaio.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // page:4 sartu ondoren pisu totala muga gainditzen da (1200 > 1024), sarbidea izan gabeko page:2 kendu egiten da.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Pisuen muga gainditzen duen idazketa baztertzen da, eta sarrera lehiak aldatzen ez dira.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Interfaze-azalpena

- `WSieve`: trukearen gorputza
  - Eraikitzea eta egoera: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Kontsulta: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Idazketa eta ezabatzea: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: `insert`-en emaitza, `replaced` eta `evicted_li` barne
- `Iter`: trukean dauden sarrerak berrietik zahenietara aztertzen dituen iteratzailea, sarbide-markak ez aldatzen dituena
- `Error`: errore-enumerazioa (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), `Display` eta `core::error::Error` inplementatzen dituena
