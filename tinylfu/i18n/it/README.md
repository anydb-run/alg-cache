# tinylfu

Filtro di ammissione a frequenza TinyLFU a memoria fissa, basato su CM sketch, filtro Bloom guardiano e decadimento periodico per dimezzamento, che intercetta il traffico di scansione singola con un overhead di memoria estremamente ridotto, migliorando il tasso di hit della cache.

Supporta l'esecuzione in ambienti senza standard library; il decadimento per dimezzamento e la cancellazione sono accelerati dalle istruzioni vettoriali [fearless_simd](https://crates.io/crates/fearless_simd), l'hashing delle chiavi grezze è fornito da [ihash](https://crates.io/crates/ihash), senza alcun codice unsafe.

${ ./bench.md }

## Esempio di utilizzo

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inizializza il filtro per circa 1024 elementi attivi.
  let mut filter = TinyLfu::new(1024);

  // Registra più volte le chiavi calde, una sola volta le chiavi fredde.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Richiede la stima di frequenza di un singolo elemento.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Ammette solo se la frequenza del candidato è strettamente superiore a quella dell'elemento da espellere.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Registrazione in batch e interrogazione in batch di chiavi pre-hashate.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Dimezza lo sketch tramite istruzioni vettoriali e svuota il filtro guardiano.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Specifiche dell'interfaccia

- `TinyLfu::new`: in base alla scala prevista delle chiavi calde, deriva automaticamente la larghezza dello sketch, la larghezza in bit del filtro guardiano e la soglia di dimezzamento.
- `TinyLfu::with_params`: specificare esplicitamente la larghezza dello sketch, la larghezza in bit del filtro guardiano e la soglia di decadimento; arrotondamento automatico all'alto alla potenza di due superiore e gestione sicura di valori zero o parametri estremamente piccoli; quando la larghezza in bit del guardiano è zero, il filtraggio guardiano viene saltato; quando la soglia è zero, il dimezzamento automatico viene disattivato.
- `record_hash`, `record_key`: registra un singolo accesso e restituisce la stima di frequenza corrente dopo saturazione.
- `record_batch`: registrazione in batch di chiavi pre-hashate; nell'intervallo in cui non si è attivata la finestra di decadimento, percorre il percorso rapido a intercalamento.
- `estimate_hash`, `estimate_key`: interroga la stima di frequenza corrente di un singolo elemento.
- `estimate_batch`: interrogazione in batch a intercalamento della stima di frequenza per il prefisso sovrapposto di due slice.
- `admit_hash`, `admit_key`: restituisce true quando la frequenza del candidato è strettamente superiore a quella dell'elemento da espellere.
- `reset`: dimezza i contatori dello sketch tramite istruzioni vettoriali, azzera il filtro guardiano e dimezza il conteggio di campionamento.
- `clear`: azzera lo sketch, il filtro guardiano e il conteggio di campionamento.
- `memory_bytes`: restituisce il numero di byte di memoria heap occupati dai buffer dello sketch e del filtro guardiano.

## Punti di progettazione

- Il conteggio delle frequenze utilizza contatori saturi a 4 bit con limite fisso a 15, per impedire che chiavi hotspot monopolizzino a lungo e mantenere un'occupazione di memoria minima.
- Ogni blocco di 8 byte impacchetta quattro righe di contatori; una singola interrogazione o aggiornamento ricade sulla stessa riga di cache, mentre all'esterno si presenta come array di byte continuo per favorire il dimezzamento vettoriale.
- Il filtro guardiano intercetta le chiavi al primo apparire, evitando che i dati di una scansione una tantum inquinino lo sketch principale; viene azzerato in sincronia al dimezzamento.
- Per impostazione predefinita, la feature `std` è abilitata per il rilevamento dinamico degli insiemi di istruzioni vettoriali; disattivando le feature predefinite si ricade sul percorso scalare puramente sicuro, con piena compatibilità per ambienti senza standard library.
