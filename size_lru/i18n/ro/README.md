# size_lru

Cachează obiecte de lungime variabilă pe baza unui buget în octeți. LHD elimină prioritar intrările cu un număr estimat de accesorii reușite pe octet mai mic, pe baza intervalului recent de acces și a istoricului de accesorii reușite.

Stocarea de obiecte poate utiliza acest cache pentru metadate sau fragmente populare. Cheia de cache ar trebui să includă versiunea obiectului și poziția fragmentului, pentru a evita citirea conținutului vechi după o scriere de suprascriere.

## Utilizare

Codul complet, gata de rulare, este disponibil în [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Înainte de eliminarea unei intrări, valoarea care urmează a fi eliminată poate fi citită
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Eliminare key={key} val={val}");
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

  // Apoi se scrie o nouă intrare pentru a declanșa eliminarea
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parametri de dimensiune

`size` din `set` reprezintă numărul de octeți ocupați de valoarea în sine. Cache-ul adaugă automat o cheltuială fixă de `ENTRY_OVERHEAD` (96 de octeți) pentru fiecare înregistrare și o include în buget.

Când o singură înregistrare, împre

Bugetul restricționează doar totalul contabilizat al elementelor. Spațiul rezervat al contenerelor, tabelele statistice și alocările de stivă nedeclarate influențează utilizarea reală a memoriei. La stocarea în cache a obiectelor mari, facturarea poate fi făcută pe fragmente, pentru a evita trunchierea lungimilor care depășesc intervalul `u32`.

## Callback de evictare

`OnRm` se declanșează înainte de ștergere sau evictare, iar valoarea care urmează a fi eliminată poate fi citită prin `cache.peek(key)`. Callback-ul primește doar o referință read-only la cache și nu poate modifica starea acestuia. Suprascrierile care încap în buget nu declanșează callback-ul.

Când nu este necesar un callback, utilizați `Lhd::new(max)`; callback-ul implicit `NoOnRm` nu execută nicio acțiune suplimentară.

## Interfețe

- `Lhd::new(max)`: creează un cache cu bugetul specificat în octeți.
- `Lhd::with_on_rm(max, on_rm)`: creează un cache cu callback de ștergere.
- `get(&mut self, key)`: citește valoarea și actualizează statisticile de hit.
- `peek(&self, key)`: citește valoarea, fără a actualiza statisticile de hit.
- `set(&mut self, key, val, size)`: scrie sau actualizează un element; la depășirea bugetului, se elimină elemente.
- `rm(&mut self, key)`: șterge elementul pe baza cheii.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: afișează sau ajustează dinamic bugetul în octeți (la reducerea capacității, se elimină imediat elemente conform LHD și se declanșează `OnRm`), afișează numărul de elemente și dacă cache-ul este gol.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: eșantionarea memoriei libere multiplatformă (pe Linux combină cgroup v2 cu `/proc/meminfo`, pe macOS citește `host_statistics64`) și un controler de adaptare a capacității cu limitare la granițe superioară și inferioară, repartizare uniformă pe fragmente și anti-debouncing cu întârziere.
- `SizeLru`: interfață generică de cache, implementată atât de `Lhd`, cât și de `NoCache`.
- `NoCache`: cache no-op, poate dezactiva cache-ul în codul generic sau poate servi ca referință de bază.
- `ENTRY_OVERHEAD`: constanta pentru overhead-ul fix pe înregistrare.

## Proiectare

- Metadatele calde sunt separate de încărcătura rece. La eliminarea prin eșantionare se scanează doar tabelul de metadate (înregistrări de câte 16 octeți), reducând nerealizările de linie de cache.
- Indicele împachetează un hash de 32 de biți și un slot de 32 de biți într-un `u64`; cheia se păstrează doar în încărcătură, evitând clonarea repetată. Sondarea liniară, combinată cu ștergerea prin deplasare înapoi, previne acumularea de tombstone.
- Încărcătura stochează valoarea hash a cheii; la eliminarea sau mutarea elementului de la final nu este necesară re-scanearea căii obiectului.
- La pornirea la rece se utilizează în comun un tabel de densitate read-only. Fiecare categorie de vârstă își alocă la cerere tabelele de hit-uri, eliminări și densitate. Atenuarea periodică procesează doar categoriile activate.
- Cache-urile mici parcurg elementele candidate, cele mari eșantionează aleatoriu, comparând cel mult 256 de elemente. Procesul se oprește imediat ce se întâlnește densitate zero. La extinderea unui element existent, acesta este mai întâi scos din mulțimea de candidate, pentru a evita eliminarea imediată.

## Complexitate

Când distribuția hash-ului este uniformă și lungimea cheilor este fixă, timpul așteptat pentru interogări și ștergeri este O(1). O scriere care elimină e elemente are un timp amortizat așteptat de O(1 + e). Pentru cheile lungi se adaugă costurile de hash și comparație; callback-urile, distrugerea obiectelor și actualizările statistice periodice influențează, de asemenea, latența operațională.

Tablourile contigue și indicele ocupă o memorie proporțională cu numărul maxim istoric de elemente, capacitatea fiind păstrată și după ștergere. Fiecare tabel statistic ocupă 16 KiB; cu toate activate, fiecare instanță consumă în total 672 KiB.

Se bazează pe [fastrand](https://crates.io/crates/fastrand) pentru eșantionare și pe [ihash](https://crates.io/crates/ihash) pentru calculul hash-ului.

## Context

În 1966, László Bélády a propus strategia optimă de eliminare din cache, MIN/OPT: eliminarea elementului care va fi accesat cel mai târziu în viitor. Această strategie necesită cunoașterea prealabilă a solicitărilor viitoare și nu poate fi implementată direct.

În 2018, Nathan Beckmann și colaboratorii au publicat la NSDI lucrarea [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), în care au modelat eliminarea din cache ca pe o problemă de optimizare a maximizării numărului de hit-uri sub o memorie fixă. Pe baza acceselor istorice se estimează numărul așteptat de hit-uri, care se împarte la dimensiunea elementului pentru a obține densitatea de hit, pe baza căreia se alege elementul de eliminat.
