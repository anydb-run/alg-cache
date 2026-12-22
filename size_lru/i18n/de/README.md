# size_lru

LHD speichert variable Objekte unter Berücksichtigung des Byte-Budgets. Basierend auf den kürzesten Zugriffsintervallen und historischen Trefferquoten werden Einträge mit einer geringeren erwarteten Trefferanzahl pro Byte bevorzugt entfernt.

Der Objektspeicher kann zum Cachen von Metadaten oder häufig genutzten Shards verwendet werden. Der Cache-Schlüssel sollte die Objektversion und die Shard-Position enthalten, um nach einem Überschreiben das Lesen veralteter Inhalte zu vermeiden.

## Verwendung

Den vollständigen, lauffähigen Code finden Sie unter [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Vor dem Entfernen kann der zu löschende Wert gelesen werden
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Entferne key={key} val={val}");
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

  // Anschließend wird ein weiterer Eintrag geschrieben, der die Entfernung auslöst
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Größenparameter

Bei `set` gibt `size` die Byte-Anzahl des Werts selbst an. Der Cache fügt jedem Eintrag automatisch einen festen Overhead von `ENTRY_OVERHEAD` (96 Bytes) hinzu und berücksichtigt diesen im Budget.

Ein einzelner Eintrag wird nicht geschrieben, wenn er einschließlich Overhead das Budget überschreitet. Falls der Schlüssel bereits existiert, wird der alte Eintrag entfernt und der Callback ausgelöst.

Das Budget beschränkt lediglich die Summe der verbuchten Einträge. Vom Container reservierter Speicher, Statistiktabellen und nicht deklarierte Heap-Allokationen beeinflussen den tatsächlichen Speicherbedarf. Beim Cachen großer Objekte kann die Abrechnung nach Shards erfolgen, um das Abschneiden von Längen, die den Bereich von `u32` überschreiten, zu vermeiden.

## Callback bei Entfernung

`OnRm` wird vor dem Löschen oder Entfernen ausgelöst. Über `cache.peek(key)` kann der zu löschende Wert gelesen werden. Der Callback erhält lediglich eine schreibgeschützte Referenz auf den Cache und darf dessen Zustand nicht ändern. Überschreibende Schreibvorgänge, die noch ins Cache passen, lösen keinen Callback aus.

Wird kein Callback benötigt, verwenden Sie `Lhd::new(max)`. Der Standard-Callback `NoOnRm` führt keine zusätzlichen Aktionen aus.

## Schnittstellen

- `Lhd::new(max)`: Erstellt einen Cache mit dem angegebenen Byte-Budget.
- `Lhd::with_on_rm(max, on_rm)`: Erstellt einen Cache mit einem Callback für Löschvorgänge.
- `get(&mut self, key)`: Liest den Wert und aktualisiert die Trefferstatistik.
- `peek(&self, key)`: Liest den Wert, ohne die Trefferstatistik zu aktualisieren.
- `set(&mut self, key, val, size)`: Schreibt oder aktualisiert einen Eintrag; bei Budgetüberschreitung werden Einträge entfernt.
- `rm(&mut self, key)`: Löscht den Eintrag anhand des Schlüssels.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Zeigen das Byte-Budget an oder passen es dynamisch an (bei einer Reduzierung werden sofort gemäß LHD Einträge entfernt und `OnRm` ausgelöst). Außerdem können die Anzahl der Einträge und der Leere-Zustand abgefragt werden.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Plattformübergreifende Abtastung des freien Speichers (unter Linux werden cgroup v2 und `/proc/meminfo` kombiniert, unter macOS wird `host_statistics64` gelesen) sowie ein adaptiver Regler für die Kapazitätsanpassung mit unteren und oberen Schranken, gleichmäßiger Aufteilung auf Shards und Hysteresedämpfung.
- `SizeLru`: Allgemeine Cache-Schnittstelle, die sowohl von `Lhd` als auch von `NoCache` implementiert wird.
- `NoCache`: Ein Cache ohne Operationen, der in generischem Code zum Deaktivieren des Caches oder als Baseline verwendet werden kann.
- `ENTRY_OVERHEAD`: Konstante für den festen Overhead pro Eintrag.

## Design

- Heiße Metadaten und kalte Nutzdaten werden getrennt. Bei der gesteuerten Entfernung werden nur Metadaten-Arrays mit 16-Byte-Einträgen gescannt, wodurch Cache-Line-Misses reduziert werden.
- Der Index packt einen 32-Bit-Hash und eine 32-Bit-Position in ein `u64`. Der Schlüssel wird nur in den Nutzdaten gespeichert, um wiederholte Klone zu vermeiden. Lineare Sondierung in Kombination mit Verschiebelöschungen verhindert die Ansammlung von Tombstones.
- Die Nutzdaten speichern den Hash des Schlüssels, sodass beim Entfernen oder Verschieben von Einträgen am Ende keine erneute Suche nach den Objektspfaden erforderlich ist.
- Beim Kaltstart wird eine gemeinsame schreibgeschützte Dichtetabelle verwendet. Für jede Alterskategorie werden bei Bedarf Arrays für Treffer, Entfernung und Dichte allokiert. Die periodische Dekay-Verarbeitung betrifft nur die aktivierten Kategorien.
- Bei kleinen Caches werden alle Kandidaten durchlaufen, bei großen Caches werden zufällig bis zu 256 Einträge verglichen. Sobald eine Dichte von null gefunden wird, kann die Suche beendet werden. Beim Vergrößern eines vorhandenen Eintrags wird dieser zunächst aus der Kandidatenmenge entfernt, um eine sofortige Entfernung zu verhindern.

## Komplexität

Bei gleichmäßiger Hash-Verteilung und festen Schlüssellängen beträgt die erwartete Zeit für Abfragen und Löschvorgänge O(1). Ein Schreibvorgang, der e Einträge entfernt, hat eine erwartete amortisierte Zeit von O(1 + e). Bei langen Schlüsseln müssen zusätzlich die Kosten für Hashing und Vergleich berücksichtigt werden. Auch Callbacks, Destruktoren und periodische Statistikaktualisierungen beeinflussen die Latenz pro Vorgang.

Der Speicherbedarf der kontinuierlichen Arrays und des Indexes ist proportional zur historisch maximalen Anzahl von Einträgen; nach dem Löschen bleibt die Kapazität erhalten. Jedes Statistikarray belegt 16 KiB; bei Aktivierung aller Arrays benötigt jede Instanz insgesamt 672 KiB.

Abhängigkeiten: [fastrand](https://crates.io/crates/fastrand) für die Stichprobenziehung, [ihash](https://crates.io/crates/ihash) für die Hash-Berechnung.

## Hintergrund

1966 schlug László Bélády die optimale Cache-Entfernungsstrategie MIN/OPT vor: Es wird der Eintrag entfernt, der in Zukunft am spätesten erneut benötigt wird. Da diese Strategie den zukünftigen Zugriff voraussehen muss, kann sie nicht direkt implementiert werden.

2018 veröffentlichten Nathan Beckmann et al. auf der NSDI [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann). Darin wird die Cache-Entfernung als Optimierungsproblem formuliert, bei dem bei festem Speicher die Trefferanzahl maximiert werden soll. Mithilfe historischer Zugriffe wird die erwartete Trefferanzahl geschätzt und durch die Eintragsgröße geteilt, um die Trefferdichte zu erhalten. Auf dieser Basis wird der zu entfernende Eintrag ausgewählt.
