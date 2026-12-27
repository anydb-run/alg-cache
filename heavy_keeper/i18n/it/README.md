# heavy_keeper

Tracciatore di chiavi calde a memoria fissa per ambienti `no_std`, che implementa l'algoritmo di decadimento esponenziale HeavyKeeper.

Memorizza fingerprint e conteggi in una tabella a bucket SoA di dimensione fissa, abbinata a un min-heap limitato per mantenere il Top-K; le scritture di chiavi fredde non comportano alcuna allocazione sul heap.

Supporta l'accelerazione del decadimento batch e della stima batch tramite [fearless_simd](https://crates.io/crates/fearless_simd); il calcolo degli hash utilizza [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Caratteristiche

- Ocupazione di memoria fissa: la tabella a bucket è organizzata in layout SoA con `fp_li` e `count_li` memorizzati separatamente; la capacità della tabella e gli slot Top-K sono determinati al momento della creazione
- Decadimento esponenziale: la probabilità di decadimento è calcolata a tempo di compilazione tramite tabella a virgola fissa; è integrato un generatore pseudo-casuale deterministico `xorshift64*`; nessun'operazione in virgola mobile a runtime
- Zero allocazioni per chiavi fredde: si alloca una copia dei byte della chiave solo quando una chiave entra nel min-heap limitato o vi sostituisce un elemento
- Vettorizzazione portabile: il decadimento half-life batch e la stima di frequenza batch vengono eseguiti tramite `fearless_simd`; con `std` disabilitato, si usa automaticamente un'implementazione scalare
- Zero codice non sicuro: scritto interamente in Rust safe; i parametri fuori intervallo vengono automaticamente clampati, senza panico

## Esempio d'uso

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

  // Output della capacità fissa della tabella, soglia del heap e stima per singola chiave
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Stima batch di un insieme di hash precalcolati
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Output delle chiavi calde in ordine decrescente di conteggio
  println!("top_li        : {:?}", tracker.top_li());

  // Decadimento half-life globale e svuotamento per riuso
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Spiegazione dell'interfaccia

- `HeavyKeeper::new(k, width, depth)`: crea un tracciatore con Top-K massimo, larghezza del bucket e numero di righe specificati; larghezza e numero di righe vengono automaticamente clampati, la larghezza viene arrotondata per eccesso a una potenza di 2
- `HeavyKeeper::with_k(k)`: crea un tracciatore con la configurazione L1 di default
- `record(key)`: calcola l'hash e registra un'occorrenza della chiave, restituendo la frequenza stimata attuale
- `record_with_hash(hash, key)`: registra un'occorrenza della chiave usando un hash precalcolato; accede al min-heap solo se la chiave può entrare nel Top-K
- `record_hash(hash)`: aggiorna solo i conteggi nella tabella a bucket, senza toccare il heap Top-K
- `estimate(key)`: restituisce la frequenza stimata attuale della chiave
- `estimate_hash(hash)`: restituisce la frequenza stimata in base a un hash precalcolato
- `estimate_batch(hash_li, out)`: stima vettorizzata batch delle frequenze degli hash nell'intervallo di prefisso comune
- `decay_all()`: usa `fearless_simd` per eseguire un right-shift (dimezzamento) globale dei conteggi della tabella a bucket e del Top-K, e rimuove le voci azzerate
- `decay_all_scalar()`: implementazione scalare di riferimento del decadimento half-life globale, per verifica di confronto
- `top_li()`: restituisce un slice delle chiavi calde ordinate per frequenza stimata decrescente, con i rispettivi conteggi
- `min_top_count()`: restituisce il conteggio minimo del min-heap quando pieno; restituisce zero se il heap non è pieno o se il limite è zero
- `clear()`: svuota la tabella a bucket, il Top-K e lo stato del generatore casuale
- `memory_bytes()`: restituisce la capacità fissa in byte della tabella a bucket e degli slot Top-K, non includendo il contenuto a lunghezza variabile delle chiavi calde già trattenute
