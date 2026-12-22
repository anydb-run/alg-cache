# size_lru

Buforuje obiekty o zmiennej długości w ramach budżetu bajtowego. LHD, na podstawie odstępu od ostatniego dostępu i historycznych trafień, w pierwszej kolejności usuwa wpisy o niższej oczekiwanej liczbie trafień na bajt.

Magazyn obiektów może go używać do buforowania metadanych lub gorących fragmentów. Klucz bufora powinien zawierać wersję obiektu i pozycję fragmentu, aby uniknąć odczytania nieaktualnej zawartości po nadpisaniu.

## Użycie

Pełny, gotowy do uruchomienia kod znajduje się w [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Przed usunięciem można odczytać wartość, która zostanie usunięta
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Usuwany wpis key={key} val={val}");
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

  // Następnie zapisz kolejny wpis, aby wywołać usunięcie
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parametry rozmiaru

Parametr `size` w `set` określa liczbę bajtów zajmowanych przez samą wartość. Bufor automatycznie dodaje do każdego wpisu stały narzut `ENTRY_OVERHEAD` (96 bajtów) i wlicza go do budżetu.

Jeśli pojedynczy wpis wraz z narzutem przekracza budżet, nie zostanie zapisany. Jeśli klucz już istnieje, stary wpis zostanie usunięty, a wywołanie zwrotne zostanie uruchomione.

Budżet ogranicza jedynie łączną kwotę rozliczaną za wpisy. Rezerwowana przez kontener przestrzeń, tabele statystyk oraz niezadeklarowane alokacje na stercie wpływają na rzeczywiste zużycie pamięci. Przy buforowaniu dużych obiektów można rozliczać fragmentami, aby uniknąć obcięcia długości przekraczającej zakres `u32`.

## Wywołania zwrotne przy usunięciu

`OnRm` jest wywoływane przed usunięciem lub odrzuceniem wpisu; za pomocą `cache.peek(key)` można odczytać wartość, która zostanie usunięta. Wywołanie zwrotne otrzymuje jedynie odczytywalny odnośnik do bufora i nie może modyfikować jego stanu. Nadpisanie mieszczące się w dostępnej przestrzeni nie uruchamia wywołania zwrotnego.

Jeśli wywołania zwrotne nie są potrzebne, należy użyć `Lhd::new(max)`; domyślne wywołanie zwrotne `NoOnRm` nie wykonuje żadnych dodatkowych działań.

## Interfejs

- `Lhd::new(max)`: Tworzy bufor o określonym budżecie bajtowym.
- `Lhd::with_on_rm(max, on_rm)`: Tworzy bufor z wywołaniem zwrotnym przy usunięciu.
- `get(&mut self, key)`: Odczytuje wartość i aktualizuje statystyki trafień.
- `peek(&self, key)`: Odczytuje wartość bez aktualizacji statystyk trafień.
- `set(&mut self, key, val, size)`: Zapisuje lub aktualizuje wpis; w przypadku przekroczenia budżetu usuwa wpisy.
- `rm(&mut self, key)`: Usuwa wpis według klucza.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Wyświetlają lub dynamicznie dostosowują budżet bajtowy (podczas zmniejszania natychmiast usuwane są wpisy zgodnie z LHD i uruchamiane jest `OnRm`), sprawdzają liczbę wpisów oraz to, czy bufor jest pusty.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Wieloplatformowe próbkowanie wolnej pamięci (w Linuxie łączące dane z cgroup v2 i `/proc/meminfo`, a na macOS odczytujące `host_statistics64`) oraz adaptacyjny regulator pojemności z ograniczeniami górnymi i dolnymi, równomiernym podziałem na fragmenty i histerezą tłumiącą drgania.
- `SizeLru`: Ogólny interfejs bufora; zaimplementowany zarówno przez `Lhd`, jak i `NoCache`.
- `NoCache`: Bufor wykonujący żadne operacje; może posłużyć do wyłączenia buforowania w kodzie generycznym lub jako punkt odniesienia.
- `ENTRY_OVERHEAD`: Stała określająca stały narzut na każdy wpis.

## Projekt

- Oddzielenie gorących metadanych od zimnych danych. Podczas próbkowania w celu usunięcia skanowana jest jedynie tablica metadanych, w której każdy wpis zajmuje 16 bajtów, co zmniejsza liczbę nietrafień w linii bufora.
- Indeks pakuje 32-bitowy hash i 32-bitowy slot w jeden `u64`, a klucz jest przechowywany wyłącznie w danych, co pozwala uniknąć wielokrotnego klonowania. Przeszukiwanie liniowe w połączeniu z usuwaniem przez przesuwanie zapobiega gromadzeniu się „nagrobków”.
- Dane przechowują hash klucza, dzięki czemu podczas usuwania i przemieszczania ostatniego wpisu nie ma potrzeby ponownego skanowania ścieżki obiektu.
- Podczas pierwszego uruchomienia współdzielona jest tablica gęstości przeznaczona wyłącznie do odczytu. Dla każdej kategorii wieku alokowane są na żądanie tablice trafień, usunięć i gęstości. Okresowe osłabienie dotyczy jedynie włączonych kategorii.
- W małych buforach przeglądani są wszyscy kandydaci, a w dużych losowo próbkowanych jest maksymalnie 256 wpisów. Proces można przerwać po napotkaniu zerowej gęstości. Podczas powiększania istniejącego wpisu jest on najpierw usuwany ze zbioru kandydatów, aby uniknąć natychmiastowego odrzucenia.

## Złożoność

Przy równomiernym rozkładzie haszy i stałej długości kluczy oczekiwany czas wyszukiwania i usuwania wynosi O(1). Usunięcie e wpisów podczas jednego zapisu ma oczekiwany czas amortyzowany O(1 + e). W przypadku długich kluczy należy uwzględnić również koszty haszowania i porównywania; na opóźnienie pojedynczej operacji wpływają także wywołania zwrotne, destrukcja oraz okresowe aktualizacje statystyk.

Zużycie pamięci przez ciągłe tablice i indeksy jest proporcjonalne do maksymalnej historycznej liczby wpisów; po usunięciu wpisów rezerwowana przestrzeń jest zachowywana. Każda tablica statystyk zajmuje 16 KiB, a po włączeniu wszystkich instancja zużywa łącznie 672 KiB.

Zależy od [fastrand](https://crates.io/crates/fastrand) do próbkowania oraz [ihash](https://crates.io/crates/ihash) do obliczania haszy.

## Tło

W 1966 roku László Bélády zaproponował optymalną strategię usuwania z bufora MIN/OPT: usuwanie wpisu, do którego dostęp nastąpi najpóźniej w przyszłości. Strategia ta wymaga znajomości przyszłych żądań, dlatego nie może być bezpośrednio zaimplementowana.

W 2018 roku Nathan Beckmann i współpracownicy opublikowali na konferencji NSDI pracę [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), w której modelują usuwanie z bufora jako problem optymalizacji polegający na maksymalizacji liczby trafień przy stałej ilości pamięci. Oczekiwaną liczbę trafień szacują na podstawie historycznych dostępów, a następnie dzielą ją przez rozmiar wpisu, aby uzyskać gęstość trafień, na podstawie której wybierany jest wpis do usunięcia.
