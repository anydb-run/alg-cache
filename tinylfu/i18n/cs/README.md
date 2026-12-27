# tinylfu

Admisionový frekvenční filtr TinyLFU s konstantní pamětí, postavený na sketchi Count-Min, Bloomovském filtru hlídače a periodickém halvingovém úbytku, při extrémně nízké paměťové náročnosti blokuje jednorázové skenování a zvyšuje míru zásahů v cachí.

Podporuje běh v prostředí bez standardní knihovny; halvingový úbytek i nulování jsou urychleny vektorovými instrukcemi přes [fearless_simd](https://crates.io/crates/fearless_simd), surový hash klíčů zajišťuje [ihash](https://crates.io/crates/ihash), bez jediného nebezpečného kódu.

${ ./bench.md }

## Ukázka použití

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inicializace filtru pro přibližně 1024 aktivních položek.
  let mut filter = TinyLfu::new(1024);

  // Horký klíč zaznamenat vícekrát, studený klíč jedinkrát.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Dotaz na odhad frekvence jednotlivé položky.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Přijetí pouze tehdy, je-li frekvence kandidáta přísně vyšší než u vyřazené položky.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Hromadné zaznamenávání a hromadný dotaz na předehashované klíče.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Halving sketchu vektorovými instrukcemi a reset filtru hlídače.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Popis rozhraní

- `TinyLfu::new`: Automaticky odvodí šířku sketchu, bitovou šířku hlídače a halvingový práh podle očekávané velikosti souboru horkých klíčů.
- `TinyLfu::with_params`: Explicitně zadá šířku sketchu, bitovou šířku hlídače a práh úbytku; automaticky zaokrouhlí nahoru na mocninu dvojky a bezpečně zpracuje nulové nebo extrémně malé parametry; nulová bitová šířka hlídače přeskočí hlídání, nulový práh vypne automatický halving.
- `record_hash`, `record_key`: Zaznamená jednorázový přístup a vrátí aktuální saturovaný odhad frekvence.
- `record_batch`: Hromadně zaznamená předehashované klíče; v intervalech mimo okno spouštěcího úbytku používá propletenou rychlou cestu.
- `estimate_hash`, `estimate_key`: Dotaz na aktuální odhad frekvence jednotlivé položky.
- `estimate_batch`: Hromadný dotaz na odhady frekvencí propleteným způsobem pro překrývající se prefixy dvou řezů.
- `admit_hash`, `admit_key`: Vrací true, je-li frekvence kandidáta přísně vyšší než u vyřazené položky.
- `reset`: Pomocí vektorových instrukcí provede halving všech počítadel sketchu, vynuluje filtr hlídače a provede halving počítadele vzorkování.
- `clear`: Vynuluje sketch, filtr hlídače i počítadlo vzorkování.
- `memory_bytes`: Vrací počet bajtů heapu obsazených buferem sketchu a buferem hlídače.

## Designové zásady

- Frekvenční počítání používá čtyřbitové saturované počítadlo s pevným horním limitem 15, čímž brání dlouhodobé dominaci horkých klíčů a udržuje minimální paměťovou náročnost.
- Každý osmibajtový blok obsahuje čtyři řady počítadel; jediný dotaz i aktualizace padají do stejné cache řádky, zatímco navenek se prezentuje jako souvislé pole bajtů pro koordinaci s vektorovým halvingem.
- Filtr hlídače zachycuje klíče při prvním výskytu, aby jednorázová skenovací data neznečišťovala hlavní sketch; při halvingu se s ním synchronně vynuluje.
- Předvolená vlastnost `std` slouží k dynamické detekci sad vektorových instrukcí; po vypnutí výchozích vlastností se přepne na čistou bezpečnou skalární cestu, plně kompatibilní s prostředím bez standardní knihovny.
