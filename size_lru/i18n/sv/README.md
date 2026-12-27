# size_lru

Cachera variabla objekt enligt en bytebudget. LHD prioriterar utkastning av poster med lägre förväntad träffintensitet per byte, baserat på senaste åtkomstintervall och historisk träffstatistik.

Objektlagring kan använda den för att cacha metadata eller heta shardar. Cache-nyckeln bör innehålla objektversion och shardposition för att undvika att läsa utdaterad innehåll efter en skrivöverstyrning.

## Användning

Komplett körbar kod finns i [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Värdet som ska tas bort kan läsas innan utkastning
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Utkastar key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // Skriv en post till som utlöser utkastning
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Störrelseparametrar

`size` i `set` anger antalet byte som värdet själv upptar. Cachen lägger automatiskt till den fasta överhånget `ENTRY_OVERHEAD` (96 byte) per post och räknar in det i budgeten.

En post som tillsammans med sin överhång överskrider budgeten skrivs inte. Om nyckeln redan finns tas den gamla posten bort och återskick utlöses.

Budgeten begränsar endast den totalt bokförda poststorleken. Behållarns reserverat utrymme, statistiktabeller och anmälningslösa heapallokeringar påverkar den faktiska minnesanvändningen. Vid cachning av stora objekt kan shardvis fakturering användas för att undvika avrundning av längder som överstiger `u32`-intervallet.

## Utkastningsåterskick

`OnRm` utlöses före borttagning eller utkastning; värdet som ska tas bort kan läsas via `cache.peek(key)`. Återskicket får endast ett skrävläsning av cachen och kan inte ändra cachen tillstånd. En skrivöverstyrning som ryms utlöser inte återskick.

Använd `Lhd::new(max)` när inget återskick behövs; standardåtersicket `NoOnRm` utför inga ytterligare åtgärder.

## Gränssnitt

- `Lhd::new(max)`: Skapar en cache med angiven bytebudget.
- `Lhd::with_on_rm(max, on_rm)`: Skapar en cache med bortagningsåterskick.
- `get(&mut self, key)`: Läser värdet och uppdaterar träffstatistiken.
- `peek(&self, key)`: Läser värdet utan att uppdatera träffstatistiken.
- `set(&mut self, key, val, size)`: Skriver eller uppdaterar en post; utkastar vid budgetöverskridning.
- `rm(&mut self, key)`: Tar bort post via nyckel.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Visa eller justera bytebudgeten dynamiskt (vid minskning sker omedelbar LHD-utkastning som utlöser `OnRm`); visa antalet poster och om cachen är tom.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Plattformsövergripande provtagning av ledigt minne (Linux kombinerar cgroup v2 med `/proc/meminfo`, macOS läser `host_statistics64`) samt en adaptiv storleksskalningskontroller med klämning till övre/nedre gränser, jämn shardfördelning och hysteris-debounce.
- `SizeLru`: Generiskt cachegränssnitt, implementerat av både `Lhd` och `NoCache`.
- `NoCache`: No-op-cache, kan användas för att inaktivera cachen i generisk kod eller som baslinje.
- `ENTRY_OVERHEAD`: Konstant för fast överhång per post.

## Design

- Het metadata separeras från kall last. Vid utkastning via stickprovning skannas endast metadataarrayen (16 byte per post), vilket minskar missar i cacheliner.
- Indexet packar en 32-bitars hash och en 32-bitars slot i ett `u64`; nyckeln sparas endast i lasten för att undvika upprepade kloningar. Linjär sondering med backshift-borttagning, ingen ackumulering av gravmarkörer.
- Lasten sparar nyckelns hashvärde, så vid utkastning och flyttning av sista posten behövs ingen ny genomsökning av objektets sökväg.
- Vid kallstart delas en skrävläslig densitetstabell. Hit-, utkastnings- och densitetsarrayer tilldelas per ålderskategori efter behov. Periodisk utdödning hanterar endast aktiverade kategorier.
- Små cacher traverserar kandidaterna, stora cacher tar slumpmässiga stickprov; högst 256 poster jämförs. Processen kan avbrytas vid noll densitet. Vid utökning av en befintlig post tas den först ur kandidatmängden för att undvika omedelbar utkastning.

## Komplexitet

Vid jämn hashfördelning och fast nyckellängd är den förväntade tidsåtgången för hämtning och borttagning O(1). En skrivning som utkastar e poster ger förväntad amorterad tidsåtgång O(1 + e). Långa nycklar tillför hash- och jämförelsekostnad; återskick, destruktorer och periodisk statistikuppdatering påverkar även den enskilda latensen.

Kontinuerliga arrayer och index upptar minnesmängd proportional mot historiskt max antal poster; kapacitet bevaras efter borttagning. Varje statistikarray upptar 16 KiB; vid full aktivering totalt 672 KiB per instans.

Beroende av [fastrand](https://crates.io/crates/fastrand) för stickprovning och [ihash](https://crates.io/crates/ihash) för hashberäkning.

## Bakgrund

1966 föreslog László Bélády den optimerade cacheutkastningsstrategin MIN/OPT: utkasta den post som framsättningsvis besöks sentast. Strategin kräver förutsikt över framtida begäranden och kan inte direkt implementeras.

2018 publicerade Nathan Beckmann mfl. artikeln [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) i NSDI, där cacheutkastning modelleras som ett optimeringsproblem med maximerat antal träffar vid fixt minne. Historiska åtkomster används för att uppskatta förväntat antal träffar, som sedan divideras med poststorleken för att få träffdensitet, vilken styr valet av utkastningsobjekt.
