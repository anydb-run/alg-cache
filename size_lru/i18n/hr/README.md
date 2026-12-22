# size_lru

Predmemorirajte objekte promjenjive veličine unutar proračuna po bajtovima. LHD, na temelju najnovijih intervala pristupa i povijesnih podataka o pogocima, prvo uklanja stavke s nižim očekivanim brojem pogodaka po bajtu.

Pohrana objekata može ga koristiti za predmemoriranje metapodataka ili popularnih dijelova. Ključ predmemoriranja trebao bi sadržavati verziju objekta i položaj dijela kako bi se izbjeglo čitanje zastarjelih sadržaja nakon prepisivanja.

## Korištenje

Cjelovit izvršni kod nalazi se u [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Prije uklanjanja moguće je pročitati vrijednost koja će biti uklonjena
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Uklanja se key={key} val={val}");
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

  // Zatim upišite još jednu stavku kako biste pokrenuli uklanjanje
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Parametri veličine

Parametar `size` u `set` označava broj bajtova koji zauzima sama vrijednost. Predmemoriranje automatski svakoj stavci dodaje fiksne troškove `ENTRY_OVERHEAD` (96 bajtova) i uključuje ih u proračun.

Ako jedna stavka zajedno s troškovima premašuje proračun, neće biti upisana. Ako ključ već postoji, stara stavka uklanja se i pokreće se povratni poziv.

Proračun ograničava samo ukupno evidentirano opterećenje stavki. Rezervirani prostor spremnika, statističke tablice i neprijavljene alokacije na hrpi utječu na stvarnu potrošnju memorije. Pri predmemoriranju velikih objekata moguće je obračunavati troškove po dijelovima kako bi se izbjeglo skraćivanje duljina koje premašuju raspon `u32`.

## Povratni poziv pri uklanjanju

`OnRm` pokreće se prije brisanja ili uklanjanja, a vrijednost koja će biti uklonjena može se pročitati putem `cache.peek(key)`. Povratni poziv dobiva samo referencu na predmemoriranje za čitanje i ne može mijenjati njegovo stanje. Prepisivanje koje stane u predmemoriranje ne pokreće povratni poziv.

Ako povratni poziv nije potreban, upotrijebite `Lhd::new(max)`; zadani povratni poziv `NoOnRm` ne poduzima dodatne radnje.

## Sučelja

- `Lhd::new(max)`: stvara predmemoriranje s navedenim proračunom u bajtovima.
- `Lhd::with_on_rm(max, on_rm)`: stvara predmemoriranje s povratnim pozivom pri brisanju.
- `get(&mut self, key)`: čita vrijednost i ažurira statistiku pogodaka.
- `peek(&self, key)`: čita vrijednost bez ažuriranja statistike pogodaka.
- `set(&mut self, key, val, size)`: upisuje ili ažurira stavku te uklanja stavke ako se proračun prekorači.
- `rm(&mut self, key)`: briše stavku prema ključu.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: prikazuje ili dinamički prilagođava proračun u bajtovima (pri smanjenju odmah se provodi uklanjanje prema LHD-u i pokreće `OnRm`), prikazuje broj stavki i provjerava je li predmemoriranje prazno.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: višestruko-platformno uzorkovanje slobodne memorije (na Linuxu kombinira cgroup v2 i `/proc/meminfo`, a na macOS-u čita `host_statistics64`) te regulator adaptivnog prilagođavanja s donjim i gornjim granicama, ravnomjernom raspodjelom po dijelovima i odgađanjem radi sprječavanja titraja.
- `SizeLru`: univerzalno sučelje za predmemoriranje koje implementiraju i `Lhd` i `NoCache`.
- `NoCache`: predmemoriranje bez operacija, koje se u generičkom kodu može isključiti ili upotrijebiti kao referentna osnovna implementacija.
- `ENTRY_OVERHEAD`: konstanta fiksnih troškova po stavci.

## Dizajn

- Vrući metapodaci i hladni teret odvojeni su. Pri uklanjanju na temelju uzorkovanja skenira se samo niz metapodataka s elementima od 16 bajtova, čime se smanjuje broj promašaja predmemoriranih redaka.
- Indeks spaja 32-bitni heš i 32-bitni utor u jedan `u64`, dok se ključ pohranjuje samo u teretu kako bi se izbjeglo ponovno kloniranje. Linearno ispitivanje u kombinaciji s uklanjanjem pomakom unazad sprječava nakupljanje „nadgrobnih obilježja”.
- Teret pohranjuje heš ključa, pa pri uklanjanju i premještanju završnih stavki nije potrebno ponovno skenirati putanju objekta.
- Za hladno pokretanje zajednički se koristi tablica gustoće za čitanje. Za svaku dobnu kategoriju po potrebi se dodjeljuju nizovi pogodaka, uklanjanja i gustoće. Periodično slabljenje obrađuje samo kategorije koje su uključene.
- Za male predmemoriranja prolazi se kroz kandidate, dok se za velike predmemoriranja nasumično uzorkuje i uspoređuje najviše 256 stavki. Postupak se može zaustaviti čim se naiđe na gustoću nula. Pri povećanju postojeće stavke najprije se uklanja iz skupa kandidata kako se ne bi odmah uklonila.

## Složenost

Ako je raspodjela hešova ravnomjerna, a duljine ključeva stalne, očekivano vrijeme upita i brisanja iznosi O(1). Ako jedno upisivanje ukloni e stavki, očekivano amortizirano vrijeme iznosi O(1 + e). Kod dugih ključeva potrebno je uzeti u obzir i troškove heširanja i uspoređivanja, dok povratni pozivi, destrukcija i periodično ažuriranje statistike također utječu na pojedinačnu latenciju.

Kontinuirani nizovi i indeksi zauzimaju prostor proporcionalan najvećem povijesnom broju stavki, a kapacitet se zadržava i nakon brisanja. Svaki statistički niz zauzima 16 KiB, pa svi zajedno zauzimaju ukupno 672 KiB po instanci kada su svi uključeni.

Ovisi o [fastrand](https://crates.io/crates/fastrand) za uzorkovanje i [ihash](https://crates.io/crates/ihash) za izračunavanje heševa.

## Pozadina

Godine 1966. László Bélády predložio je optimalnu strategiju uklanjanja iz predmemoriranja MIN/OPT: uklanja se stavka koja će se najkasnije ponovno upotrijebiti. Budući da ta strategija zahtijeva predviđanje budućih zahtjeva, nije je moguće izravno implementirati.

Godine 2018. Nathan Beckmann i suradnici objavili su na konferenciji NSDI rad [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), u kojem je uklanjanje iz predmemoriranja modelirano kao optimizacijski problem maksimiziranja broja pogodaka uz ograničenu memoriju. Očekivani broj pogodaka procjenjuje se na temelju povijesnih pristupa, a zatim se dijeli veličinom stavke kako bi se dobila gustoća pogodaka, prema kojoj se odabire stavka za uklanjanje.
