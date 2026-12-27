# tinylfu

Állandó memóriahasználatú TinyLFU gyakorisági belépési szűrő, amely count-min sketchen, guard Bloom-szűrőn és periodikus felező elhalványításon alapul; rendkívül alacsony memóriaigénnyel szűri ki az egyszeri átvizsgálási forgalmat, ezzel növelve a cache találati arányát.

Szabványkönyvtár nélküli (no_std) környezetben is futtatható; a felező elhalványítást és a törlést a [fearless_simd](https://crates.io/crates/fearless_simd) vektorutasításai gyorsítják, a nyers kulcs-krát a [ihash](https://crates.io/crates/ihash) szolgáltatja, a teljes implementáció nem tartalmaz egyetlen nem biztonságos kódrészt sem.

${ ./bench.md }

## Példa használatra

```rust
use tinylfu::TinyLfu;

fn main() {
  // Kb. 1024 aktív elemre inicializálja a szűrőt.
  let mut filter = TinyLfu::new(1024);

  // Forró kulcsokat többször, hideg kulcsot egyszer rögzít.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Egy elem gyakorisági becslését lekérdezi.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Csak akkor enged belépni, ha a jelölt gyakorisága szigorúan magasabb a kiszorított eleménél.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Előre hash-olt kulcsok tömeges rögzítése és tömeges lekérdezése.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Vektorutasításokkal felezi a sketch-t, és törléssel tisztítja a guard szűrőt.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## API leírás

- `TinyLfu::new`: a várt forró kulcsok számából automatikusan levezeti a sketch szélességét, a guard bitmezőjét és a felezési küszöböt.
- `TinyLfu::with_params`: explicit módon megadja a sketch szélességét, a guard bitmezőjét és az elhalványítási küszöböt; automatikusan felfelé kerekít két hatványára, biztonságosan kezeli a nulla vagy minimális paramétereket; ha a guard bitmezője nulla, kihagyja a guard szűrést, ha a küszöb nulla, kikapcsolja az automatikus felezést.
- `record_hash`, `record_key`: egyetlen hozzáférést rögzít, és a telítettségi korlát utáni aktuális gyakorisági becslést adja vissza.
- `record_batch`: előre hash-olt kulcsokat tömegben rögzít; az elhalványítási ablakot nem elérő tartományban interjált gyorsutat használ.
- `estimate_hash`, `estimate_key`: egy elem aktuális gyakorisági becslését lekérdezi.
- `estimate_batch`: interjált módon tömegben lekérdezi két szelet átfedő előtagjának gyakorisági becsléseit.
- `admit_hash`, `admit_key`: akkor ad vissza igazat, ha a jelölt gyakorisága szigorúan magasabb a kiszorított elemnél.
- `reset`: vektorutasításokkal egyenletesen felezi a sketch számlálóit, nullázza a guard szűrőt és felezi a mintavételi számlálót.
- `clear`: nullázza a sketch-t, a guard szűrőt és a mintavételi számlálót.
- `memory_bytes`: a sketch és a guard puffert által elfoglalt halmozott memória méretét adja vissza bájtban.

## Tervezési szempontok

- A gyakorisági számlálás négybites telítődő számlálókat használ, a felső határ rögzített tizenöt; megakadályozza, hogy egy forró kulcs tartósan domináljon, miközben minimális marad a memóriaigény.
- Minden nyolc bájtbeli blokkban négy sor számláló csomagolva van; a lekérdezés és frissítés ugyanabba a cache-sorba esik, miközben kifelé folytonos bájt array-t mutat a vektoros felezéshez.
- A guard szűrő az első megjelenésű kulcsokat szűri ki, így az egyszeri átvizsgálási adatok nem szennyezik a fő sketch-t; a felezéskor szinkronban nullázza.
- Alapértelmezés szerint a `std` funkció bekapcsolva dinamikusan felismeri a vektorutasítási készletet; az alapértelmezett funkciók kikapcsolása esetén tisztán biztonságos szkaláris útra tér vissza, így teljes kompatibilitást biztosít a szabványkönyvtár nélküli környezetben.
