# wsieve

Eagraíocht tháscáin dhéchríochta (uimhríocht iontrálacha agus meáchan iomlán) bunaithe ar algartam éilgiú SIEVE (NSDI 2024), a tacaíonn le `no_std` agus `alloc`.

Úsáidtear aon chur iarrach slabhaird go inmheánach chun eochraí, luachanna, meáchain, comharthaí cuimsíochta agus naisc chreach a stóráil, i gcomhtháthaíocht le `HashTable<u32>` ó [hashbrown](https://crates.io/crates/hashbrown) agus `IHasher` ó [ihash](https://crates.io/crates/ihash) chun slabhaird a innéacsáil. Stóráiltear gach eochair in aghaidh aon uair; ar leá buaite, cuirtear an chomhartha `visited` i bhfeidhm amháin, gan nódanna creach-aibilt a bhogadh; scanann an cuirseoir éilgiú `hand` ón deisceart is sine go dtí an deisceart is nua, ag tabhairt deise eile d'iontrálacha atá cuimsithe.

## Tástáil féin-nótaí

Is é Apple M2 Max an timpeallacht tástála, ábhar `bench` á chur i ngleí (optamaithe nuair a bhíonn nascadh iomlán ar), ag comparáid LRU aibilt-éigin dhéthreo ar an ghearrán-hasaithe céanna faoin dáileadh Zipf (spás eochrach ocht n-uaire an t-ábhar, 200,000 gníomh).

- Ábhar 4096, teorainn mheáchain 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), ráta meallta 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), ráta meallta 26.88%
  - Cóimheas ama: 1.00 uaire, laghdú 3.49 pointe céadán ar an ráta meallta
- Ábhar 16384, teorainn mheáchain 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), ráta meallta 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), ráta meallta 25.40%
  - Cóimheas luais: 1.06 uaire, laghdú 0.98 pointe céadán ar an ráta meallta

## Cáilíochtaí

- Cothaítear go docht na dhá athchóras: `len() <= max_entry()` agus `weight() <= max_weight()`
- Diúltaíonn an tógáil do theorainneacha nialasa agus do theorainn iontrálacha atá thar `u32::MAX`; diúltaíonn scríobadh nó nuashonrú do mheáchain atá thar `max_weight`, agus ní athraítear staid an táscáin atá ann nuair a theipeann
- Ar an gconair buaite: níl aon athshocrú creach-aibilt, níl aon chomhcheangal ceannaird eile; tacaíonn sé le ceistianna eochrach glactha
- Forann eanga scríobhú arís-ghairithe `insert_on_evict`, ag seachaint comhcheangal `Vec` ar an gconair éilgiú ar ráta ard
- Tacaíonn sé le hiontrálacha meáchain nialasa, fós faoin teorainn iontrálacha
- Áthúsáideann sé cuimhne trí chreach slabhaird saor; is féidir le `shrink_to_fit` slabhaird bholgacha den deireadh a thabhairt ar ais agus an t-innéacs a dhreagáil
- Cruthú Rust sláinte iomlán, nialas `unsafe`

## Taispeánáil úsáide

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Comharthaítear page:1 mar cuimsithe; glanann an scanadh éilgiú deis eile dó.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Iar page:4 a chur isteach, sára meáchan iomlán thar an teorainn (1200 > 1024), a éilíonn an page:2 nach raibh cuimsithe.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Diúltófar d'fhrigheallaí atá thar an teorainn mheáchain, gan aon athrú ar na hiontrálacha atá ann.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Míniú ar an n-ábhar

- `WSieve`: an corp príomha tháscáin
  - Tógáil agus staid: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Ceist: `get`, `get_mut`, `peek`, `contains`, `iter`
  - Scríobh agus scrios: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: toradh a fhilltear ó `insert`, ina n-áirítear `replaced` agus `evicted_li`
- `Iter`: eatairéirí a dhéanann tréitriú ar na hiontrálacha cónaithe ón nua go dtí an sean, gan na comharthaí cuimsíochta a athrú
- `Error`: liosta earráide (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), a fhorchruinnaíonn `Display` agus `core::error::Error`
