# size_lru

Kešatmi mainīga garuma objektus saskaņā ar baitu budžetu. LHD, balstoties uz nesenajiem piekļuves intervāliem un iepriekšējo trāpījumu statistiku, prioritāri izgrūž ierakstus ar zemāko gaidāmo trāpījumu skaitu uz baitu.

Objekta uzglabāšana to var izmantot metadatu vai karsto šķēlu kešatmi. Kešatmi atslēgai jāietver objekta versija un šķeļa pozīcija, lai izvairītos no veca satura lasīšanas pēc pārrakstīšanas.

## Lietošana

Pilnu darbot spējīgo kodu skatīt [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Pirms izgrūšanas var izlasīt vērtību, kas tiks noņemta
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Izgrūst key={key} val={val}");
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

  // Uzzīst vēl vienu, lai izraisītu izgrūšanu
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Izmēra parametri

`set` funkcijas `size` apzīmē paša vērtība aizņemto baitu skaitu. Kešatmi automātiski katram ierakstam pievieno `ENTRY_OVERHEAD` (96 baiti) fiksētās izmaksas un iekļauj tās budžetā.

Ja viena ieraksta kopā ar izmaksām pārsniedz budžetu, tas netiek rakstīts. Ja šī atslēga jau pastāv, vecais ieraksts tiek noņemts un aktivizēts atpakaļsaucējs.

Budžets ierobežo tikai ierakstu kopējo grāmatvedību. Konteineru rezervētā vieta, statistikas tabulas un nesaziņotās krūtes atmiņas piešķirtās ietekmē faktisko atmiņas lietojumu. Kešatmo lielus objektus var aprēķināt pēc šķelām, lai izvairītos no garuma truncēšanas, kas pārsniedz `u32` diapazonu.

## Izgrūšanas atpakaļsaucējs

`OnRm` tiek aktivizēts pirms dzēšanas vai izgrūšanas; ar `cache.peek(key)` var izlasīt vērtību, kas tiks noņemta. Atpakaļsaucējs saņem tikai lasāmo kešatmi atsauces, nevar mainīt kešatmi stāvokli. Ietilpam pārrakstīšanas nerada atpakaļsaucēju.

Ja atpakaļsaucējs nav nepieciešams, izmanto `Lhd::new(max)`, noklusējuma atpakaļsaucējs `NoOnRm` nerada papildu darbības.

## Interfeiss

- `Lhd::new(max)`: izveido kešatmi ar norādīto baitu budžetu.
- `Lhd::with_on_rm(max, on_rm)`: izveido kešatmi ar dzēšanas atpakaļsaucēju.
- `get(&mut self, key)`: izlasa vērtību un atjaunina trāpījumu statistiku.
- `peek(&self, key)`: izlasa vērtību, neatjauninot trāpījumu statistiku.
- `set(&mut self, key, val, size)`: raksta vai atjaunina ierakstu, izgrūžot, ja pārsniedz budžetu.
- `rm(&mut self, key)`: dzēš pēc atslēgas.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: skatīt vai dinamiski pielāgot baitu budžetu (samazinot, nekavējoties izgrūst pēc LHD un aktivizē `OnRm`), skatīt ierakstu skaitu un vai ir tukša.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: starplatformu brīvās atmiņas paraugu ņemšana (Linux kombinē cgroup v2 un `/proc/meminfo`, macOS lasa `host_statistics64`) un adaptīvais kapacitātes pielāgošanas kontrolētājs ar augšā/apakšā robežas ierobežošanu, šķēlu vienādošanu un histerēzes notīrīšanu.
- `SizeLru`: vispārējs kešatmi interfeiss, kuram gan `Lhd`, gan `NoCache` ir realizēti.
- `NoCache`: tukšdarbības kešatmi, ko var izmantot, lai izslēgtu kešatmi ģenētiskā kodā vai kā bāzes līniju.
- `ENTRY_OVERHEAD`: katra ieraksta fiksētās izmaksas konstante.

## Dizains

- Karstās metadates un aukstā kravu ir atdalītas. Paraugu izgrūšanas laikā tiek skenēts tikai 16 baitu liels metadatu masīvs, samazinot kešatmi rindu ne-trāpījumus.
- Indekss ieliek 32 bitu hešu un 32 bitu spraugu vienu `u64`, atslēga saglabāta tikai kravā, izvairoties no dubultas klonēšanas. Lineāra pēta ar aizmugurējās pārvietošanas dzēšanu, bez tumulām uzkrāšanās.
- Kravā saglabāta atslēgas heša vērtība, izgrūšanas un beigās esošo ierakstu pārvietošanas laikā nav nepieciešams atkārtoti skenēt objektu ceļu.
- Aukstā starts lieto kopīgu lasāmo blīvuma tabulu. Katra vecuma kategorija pēc pieprasījuma piešķir trāpījumu, izgrūšanas un blīvuma masīvus. Periodiskā attālināšana apstrādā tikai iekļautās kategorijas.
- Maza kešatmi iterē kandidātus, liela kešatmi izmanto nejautu paraugu ņemšanu, salīdzinot ne vairāk kā 256 ierakstus. Sastopot nullas blīvumu, var apstāties. Palielinot esošu ierakstu, vispirms to izņem no kandidate, izvairoties no nekavēšanās izgrūšanas.

## Sarežģītība

Ja hešu sadale ir vienmērīga un atslēgu garums fiksēts, vaicājumu un dzēšanas gaidāmais laiks ir O(1). Viena rakstīšana izgrūž e ierakstus, gaidāmais izlīdzinātais laiks ir O(1 + e). Garām atslēgām jāiekļauj arī heša un salīdzināšanas izmaksas; atpakaļsaucēji, destruktori un periodiski statistikas atjauninājumi arī ietekmē viena reizes aizkuli.

Kontinuālie masīvi un indeksi aizņem vietas, kas ir proporcionāla vēsturiskajam maksimālajam ierakstu skaitam; pēc dzēšanas kapacitāte tiek saglabāta. Katrs statistikas masīvs aizņem 16 KiB, un, visiem aktivizētiem, katra instancs kopā 672 KiB.

Atkarīgs no [fastrand](https://crates.io/crates/fastrand) paraugu ņemšanai un [ihash](https://crates.io/crates/ihash) heša aprēķināšanai.

## Vēsture

1966. gadā László Bélády piedzima optimālo kešatmi izgrūšanas stratēģiju MIN/OPT: izgrūst ierakstu, kurš tiktu apmeklēts vēlākajā nākotnē. Šai stratēģijai ir nepieciešama nākotnes pieprasījumu zināšana, un to nav iespējams tieši realizēt.

2018. gadā Natienss Bekmens u.c. NSDI publicēja [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), modelējot kešatmi izgrūšanu kā optimizācijas problēmu ar fiksētu atmiņu, maksimizējot trāpījumu skaitu, izmantojot iepriekšējo piekļuvi gaidāmo trāpījumu skaita novērtēšanai, pēc tam dalot ar ieraksta izmēru, lai iegūtu trāpījumu blīvumu, pēc kura izvēlas izgrūšanas objektu.
