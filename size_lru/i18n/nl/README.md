# size_lru

Cache variabelen objecten op basis van een bytebudget. LHD geeft op basis van recente toegangstijden en historische treffergegevens de voorkeur aan het verwijderen van items met een lager verwacht aantal treffers per byte.

Objectopslag kan ermee metadata of populaire shards cachen. De cachesleutel moet de objectversie en de shardpositie bevatten, zodat na een overschrijvend schrijven geen verouderde inhoud wordt gelezen.

## Gebruik

De volledige, uitvoerbare code is te vinden in [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Vóór eliminatie kan de te verwijderen waarde worden gelezen
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Eliminatie key={key} val={val}");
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

  // Schrijf nog een item om eliminatie uit te triggeren
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Grootteparameters

De `size` van `set` geeft het aantal bytes aan dat de waarde zelf inneemt. De cache voegt automatisch een vaste overhead van `ENTRY_OVERHEAD` (96 bytes) toe per record en telt dit mee in het budget.

Als een record inclusief overhead het budget overschrijdt, wordt het niet geschreven. Als de sleutel al bestaat, wordt het oude item verwijderd en de callback geactiveerd.

Het budget beperkt alleen het totale geboekte bedrag per item. Voorbehouden ruimte in de container, statistiektabellen en ongedeclearde heap-allocaties beïnvloeden het werkelijke geheugengebruik. Bij het cachen van grote objecten kan per shard worden gefactureerd om afkapping van lengtes die de `u32`-range te boven gaan te voorkomen.

## Eliminatiecallback

`OnRm` wordt geactiveerd vóór het verwijderen of elimineren; via `cache.peek(key)` kan de te verwijderen waarde worden gelezen. De callback ontvangt alleen een read-only referentie naar de cache en mag de cachestatus niet wijzigen. Een overschrijvend schrijven dat binnen de capaciteit past, triggert geen callback.

Als geen callback nodig is, gebruik dan `Lhd::new(max)`; de standaardcallback `NoOnRm` voert geen extra acties uit.

## Interface

- `Lhd::new(max)`: creëert een cache met het opgegeven bytebudget.
- `Lhd::with_on_rm(max, on_rm)`: creëert een cache met een verwijderingscallback
- Leest de waarde en werkt de hitstatistieken bij.
- Leest de waarde zonder de hitstatistieken bij te werken.
- Schrijft of werkt een item bij; verwijdert items wanneer het budget wordt overschreden.
- Verwijdert op sleutel.
- `size(&self)`、`max(&self)`、`set_max(&mut self, max)`、`len(&self)`、`is_empty(&self)`：Bekijkt of past het bytebudget dynamisch aan (bij verkleining worden items onmiddellijk volgens LHD verwijderd en wordt `OnRm` geactiveerd), en bekijkt het aantal items en of de cache leeg is.
- Cross-platform bemonstering van vrij geheugen (Linux combineert cgroup v2 en `/proc/meminfo`, macOS leest `host_statistics64`) en een adaptieve capaciteitscontroller met onder- en bovengrenzen, gelijke verdeling over shards en hysteresis tegen schommelingen.
- `SizeLru`: Algemene cache-interface; `Lhd` en `NoCache` zijn beide geïmplementeerd.
- `NoCache`: No-op-cache; kan in generieke code de cache uitschakelen of als baseline dienen.
- `ENTRY_OVERHEAD`: Constante voor de vaste overhead per record.

## Ontwerp

- Warme metadata en koude payloads zijn gescheiden. Bij bemonsterde verwijdering wordt alleen de metadata-array van 16 bytes per item gescand, wat cache-line-misses vermindert.
- De index verpakt een 32-bits hash en een 32-bits slot in één `u64`; sleutels worden alleen in de payload opgeslagen om herhaald klonen te vermijden. Lineaire probing met backward-shift-verwijdering voorkomt ophoping van tombstones.
- De payload slaat de hash van de sleutel op, zodat bij het verwijderen en verplaatsen van het laatste item geen objectpaden opnieuw hoeven te worden gescand.
- Bij een koude start wordt een gedeelde alleen-lezen dichtheidstabel gebruikt. Per leeftijdscategorie worden hit-, verwijderings- en dichtheidsarrays op aanvraag toegewezen. Periodieke afname wordt alleen toegepast op ingeschakelde categorieën.
- Kleine caches doorlopen kandidaten, grote caches bemonsteren willekeurig, met maximaal 256 items om te vergelijken. Bij dichtheid nul kan worden gestopt. Bij vergroten van een bestaand item wordt het eerst uit de kandidatenset verwijderd om onmiddellijke verwijdering te voorkomen.

## Complexiteit

Bij uniforme hashverdeling en vaste sleutellengte is de verwachte tijd voor opzoeken en verwijderen O(1). Een schrijfactie die e items verwijdert, heeft een verwachte geamortiseerde tijd van O(1 + e). Bij lange sleutels moeten ook hash- en vergelijkingskosten worden meegerekend; callbacks, destructors en periodieke statistiekupdates beïnvloeden ook de latentie per operatie.

De continue arrays en index nemen ruimte in evenredig met het historische piekaantal items; na verwijdering blijft de capaciteit behouden. Elke statistiekarray neemt 16 KiB in beslag; wanneer alles is ingeschakeld, is dat per instantie in totaal 672 KiB.

Gebruikt [fastrand](https://crates.io/crates/fastrand) voor bemonstering en [ihash](https://crates.io/crates/ihash) voor het berekenen van hashes.

## Achtergrond

In 1966 introduceerde László Bélády de optimale cacheverwijderingsstrategie MIN/OPT: verwijder het item dat in de toekomst het laatst wordt geraadpleegd. Deze strategie vereist kennis van toekomstige verzoeken en kan niet rechtstreeks worden geïmplementeerd.

In 2018 publiceerden Nathan Beckmann et al. op NSDI [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), waarbij cacheverwijdering werd gemodelleerd als een optimalisatieprobleem om het aantal hits bij vast geheugen te maximaliseren. Met historische toegang wordt het verwachte aantal hits geschat en vervolgens gedeeld door de itemgrootte om de hitdichtheid te verkrijgen; op basis daarvan wordt het te verwijderen object gekozen.
