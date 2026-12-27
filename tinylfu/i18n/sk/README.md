# tinylfu

Frekvenčný prístupový filter TinyLFU s konštantnou pamäťou, založený na count-min skicách, watchmanovom Bloomovom filtre a periodickom halfovanom útlme; s extrémne nízkou pamäťovou náročnosťou blokuje prúd jednorazového skenovania a zvyšuje mieru zásahu cache.

Podporuje spustenie v prostredí bez štandardnej knižnice. Halfovaný útlm a nulovanie sa urýchľujú vektorovými inštrukciami prostredníctvom [fearless_simd](https://crates.io/crates/fearless_simd), hashovanie pôvodných kľúčov zabezpečuje [ihash](https://crates.io/crates/ihash), celý proces beží bez jediného nebezpečného kódu.

${ ./bench.md }

## Ukážka použitia

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inicializácia filteru pre približne 1024 aktívnych položiek.
  let mut filter = TinyLfu::new(1024);

  // Viacnásobné zaznamenanie horúcich kľúčov, jednorazové zaznamenanie chladného kľúča.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Dopyt na odhad frekvencie jednej položky.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Prístup je povolený len vtedy, keď je frekvencia kandidáta prísne vyššia než frekvencia položky určenej k vyradeniu.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Hromadné zaznamenávanie a hromadný dopyt na predhashované kľúče.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Halfovanie skice vektorovými inštrukciami a vyčistenie watchmanovho filteru.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Popis rozhrania

- `TinyLfu::new`: automatické odvodenie šírky skice, bitovej šírky watchmana a prahu halfovania podľa očakávanej veľkosti množiny horúcich kľúčov.
- `TinyLfu::with_params`: explicitné zadanie šírky skice, bitovej šírky watchmana a prahu útlmu; automatické zaokrúhlenie nahor na mocninu dvojky a bezpečná úprava nulových alebo extrémne malých parametrov; pri nulovej bitovej šírke watchmana sa watchmanove filtrovanie preskočí, pri nulovom prahu sa automatické halfovanie vypne.
- `record_hash`, `record_key`: zaznamenanie jedného prístupu a vrátenie aktuálneho odhadu frekvencie po dosiahnutí nasýtenia.
- `record_batch`: hromadné zaznamenávanie predhashovaných kľúčov; v intervale bez vyvolania útlmového okna sa používa striedaný rýchly postup.
- `estimate_hash`, `estimate_key`: dopyt na aktuálny odhad frekvencie jednej položky.
- `estimate_batch`: striedaný hromadný dopyt na odhady frekvencií prekrývajúcich sa predfixov dvoch úsekov.
- `admit_hash`, `admit_key`: vráti pravdu, keď je frekvencia kandidáta prísne vyššia než frekvencia položky určenej k vyradeniu.
- `reset`: halfovanie všetkých počítadiel skice vektorovými inštrukciami, nulovanie watchmanovho filteru a halfovanie počítadla vzoriek.
- `clear`: nulovanie skice, watchmanovho filteru a počítadla vzoriek.
- `memory_bytes`: vrátenie počtu bajtov heapovej pamäte obsadených bufferami skice a watchmana.

## Kľúčové dizajnové prvky

- Frekvenčné počítanie používa 4-bitové nasýtené počítadlá s pevnou hornou hranicou 15, čím sa zabraňuje dlhodobej monopolizácii horúcimi kľúčmi a udržiava minimálna pamäťová náročnosť.
- Do každého 8-bajtového bloku je zabalených štyri riadky počítadiel; jednorazový dopyt a aktualizácia sa uskutočnia v rámci tej istej cacheovej radu, pričom vonkajšie rozhranie ponúka súvislé pojabtové pole pre podporu vektorového halfovania.
- Watchmanov filter zachytáva kľúče pri prvom výskyte, čím zabraňuje kontaminácii hlavnej skice údajmi jednorazového skenovania; pri halfovaní sa súčasne nuluje.
- Predvolaná aktivácia feature `std` slúži na dynamickú detekciu vektorových sád inštrukcií; po vypnutí predvolaných feature sa prechádza na čisto bezpečný skalárny postup, plne kompatibilný s prostredím bez štandardnej knižnice.
