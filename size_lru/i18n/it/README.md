# size_lru

Memorizza in cache oggetti di lunghezza variabile in base a un budget di byte. LHD, in base all'intervallo di accesso più recente e alla cronologia dei hit, elimina prioritariamente le voci con un numero previsto di hit per byte inferiore.

Lo storage di oggetti può utilizzarla per memorizzare in cache metadati o shard caldi. La chiave di cache deve includere la versione dell'oggetto e la posizione dello shard, per evitare di leggere contenuti obsoleti dopo una scrittura di sovrascrittura.

## Utilizzo

Per il codice completo ed eseguibile, consultare [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Prima dell'eliminazione è possibile leggere il valore che verrà rimosso
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Eliminazione key={key} val={val}");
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

  // Scrivere un'altra voce per attivare l'eliminazione
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parametri di dimensione

Il parametro `size` di `set` indica il numero di byte occupati dal valore stesso. La cache aggiunge automaticamente a ogni record un overhead fisso di `ENTRY_OVERHEAD` (96 byte), incluso nel budget.

Se un singolo record, comprensivo dell'overhead, supera il budget, non viene scritto. Se la chiave esiste già, la vecchia voce viene rimossa e viene attivata la callback.

Il budget vincola solo il totale contabilizzato delle voci. Lo spazio riservato dal contenitore, le tabelle di statistica e le allocazioni heap non dichiarate influiscono sull'effettivo utilizzo di memoria. Quando si memorizzano in cache oggetti di grandi dimensioni, è possibile contabilizzarli per shard, evitando di troncare lunghezze che superano l'intervallo di `u32`.

## Callback di eliminazione

`OnRm` viene attivata prima della cancellazione o dell'eliminazione; è possibile leggere il valore che verrà rimosso tramite `cache.peek(key)`. La callback riceve solo un riferimento di sola lettura alla cache e non può modificarne lo stato. Le scritture di sovrascrittura che rientrano nella capacità non attivano la callback.

Se non è necessaria una callback, utilizzare `Lhd::new(max)`: la callback predefinita `NoOnRm` non esegue alcuna azione aggiuntiva.

## Interfaccia

- `Lhd::new(max)`: crea una cache con il budget di byte specificato.
- `Lhd::with_on_rm(max, on_rm)`: crea una cache con callback per le cancellazioni.
- `get(&mut self, key)`: legge il valore e aggiorna le statistiche di hit.
- `peek(&self, key)`: legge il valore senza aggiornare le statistiche di hit.
- `set(&mut self, key, val, size)`: scrive o aggiorna una voce; se il budget viene superato, vengono eliminate altre voci.
- `rm(&mut self, key)`: elimina la voce in base alla chiave.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: visualizzano o regolano dinamicamente il budget di byte (in caso di riduzione, vengono immediatamente eliminate le voci secondo LHD, attivando `OnRm`); restituiscono il numero di voci e indicano se la cache è vuota.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: campionamento della memoria libera su più piattaforme (su Linux combinano cgroup v2 e `/proc/meminfo`, su macOS leggono `host_statistics64`) e regolatore adattivo del dimensionamento con limiti inferiore e superiore, ripartizione uniforme tra shard e debounce per prevenire oscillazioni.
- `SizeLru`: interfaccia generica per le cache; sia `Lhd` che `NoCache` la implementano.
- `NoCache`: cache che non esegue alcuna operazione; può essere utilizzata nel codice generico per disattivare la cache o come baseline.
- `ENTRY_OVERHEAD`: costante che rappresenta l'overhead fisso per ogni record.

## Progettazione

- I metadati caldi e il payload freddo sono separati. Durante l'eliminazione basata su campionamento, viene scansionato solo un array di metadati da 16 byte per voce, riducendo i cache line miss.
- L'indice impacchetta un hash a 32 bit e uno slot a 32 bit in un unico `u64`; la chiave viene conservata solo nel payload, evitando clonazioni duplicate. Il probing lineare, abbinato alla rimozione con spostamento degli slot successivi, previene l'accumulo di tombe.
- Il payload conserva l'hash della chiave, così durante l'eliminazione e lo spostamento delle voci terminali non è necessario riesaminare il percorso di probing.
- Al cold start viene condivisa una tabella di densità di sola lettura. Per ciascuna classe di età vengono allocate, su richiesta, le array relative a hit, eliminazioni e densità. Il decadimento periodico riguarda solo le classi abilitate.
- Le cache piccole esaminano tutti i candidati; quelle grandi effettuano un campionamento casuale, confrontando al massimo 256 voci. L'operazione può interrompersi non appena si incontra una densità pari a zero. Quando una voce esistente viene ampliata, viene prima rimossa dall'insieme dei candidati per evitare che venga eliminata immediatamente.

## Complessità

Se la distribuzione degli hash è uniforme e la lunghezza delle chiavi è fissa, il tempo atteso per le query e le eliminazioni è O(1). Se una scrittura elimina e voci, il tempo atteso ammortizzato è O(1 + e). Per le chiavi lunghe bisogna inoltre considerare il costo dell'hashing e del confronto; callback, distruzione e aggiornamenti statistici periodici incidono anch'essi sulla latenza di un'operazione singola.

L'occupazione degli array contigui e dell'indice è proporzionale al picco storico del numero di voci; la capacità viene mantenuta anche dopo le eliminazioni. Ogni array di statistica occupa 16 KiB; con tutti abilitati, ogni istanza consuma in totale 672 KiB.

Dipende da [fastrand](https://crates.io/crates/fastrand) per il campionamento e da [ihash](https://crates.io/crates/ihash) per il calcolo degli hash.

## Contesto

Nel 1966, László Bélády propose la strategia ottimale di eliminazione dalla cache MIN/OPT: eliminare la voce che verrà utilizzata più tardi in futuro. Tale strategia richiede di conoscere in anticipo le richieste future e non può essere implementata direttamente.

Nel 2018, Nathan Beckmann e altri pubblicarono su NSDI [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), in cui modellano l'eliminazione dalla cache come un problema di ottimizzazione finalizzato a massimizzare il numero di hit con una memoria fissa: stime il numero atteso di hit sulla base della cronologia degli accessi, lo dividono per la dimensione della voce per ottenere la densità di hit e scelgono l'oggetto da eliminare in base a tale valore.
