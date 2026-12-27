# tinylfu

Scagadán ceadaigh minicíochta TinyLFU le meabhair sheasmhach, bunaithe ar dhráicheadh comhairim is-uaire, ar scagadán Bloom fogaitóra agus ar laghdú leathnú ciceach; déanann sé cur i ngleic le tráráil scana aonair le costas meabhair an-íseal agus méadaíonn sé ráta luaithhe ghearrthaisce.

Tacaíonn sé le rith i gcomhchaite gan leabharlann chaighdeánach; is féidir laghdú leathnú agus glanadh nialais a ghéarú le horduithe veictrúla [fearless_simd](https://crates.io/crates/fearless_simd), soláthraíonn [ihash](https://crates.io/crates/ihash) háiscíocht eochair bhunaidh, agus tá an cód go hiomlán saor ó chód neamhshábháilte.

${ ./bench.md }

## Taispeántas Úsáide

```rust
use tinylfu::TinyLfu;

fn main() {
  // A thosú ar an scagadán le thart ar 1024 einté ghníomhaigh.
  let mut filter = TinyLfu::new(1024);

  // Taifead na n-eochra teo go il-uar, na n-eochra fuar aon uair.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Ceist faoi mhionmheas minicíochta aonair.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Ceadú amháin nuair atá minicíocht an tionscnaimh níos airde go díreach ná an einté atá á scaipeadh.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Taifead baistí agus ceist baistí ar eochra réamh-háiscithe.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Leathnó an dráicheadh trí orduithe veictrúla agus glan an scagadán fogaitóra.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Míniú na hArdráimse

- `TinyLfu::new`: a tharraingt go huathoibríoch leithid an dráicheadh, leathanas bit an fhogaitóra agus tairseach an leathnú, bunaithe ar mhéad na n-eochra teo atá san áireamh.
- `TinyLfu::with_params`: sonraigh leithid an dráicheadh, leathanas bit an fhogaitóra agus tairseach an laghdaithe go dhíreach; a chuimiú go huathoibríoch suas go bpiuise de dhá, agus láimhseáil chuí luach nialas nó paraiméad an-bheag; nuair atá leathanas bit an fhogaitóra nialas, scaoil scagadán an fhogaitóra, agus nuair atá an tairseach nialas, dún an leathnú uathoibríoch.
- `record_hash`, `record_key`: taifead cuairt aonair agus tabhair an mionmheas minicíochta reatha sáthaigh ar ais.
- `record_batch`: taifead eochra réamh-háiscithe i mbaistí, agus ar an bpath ghéar ilchríochta laistigh d'eatramh nach ngnóthaíonn an fuinneog laghdaithe.
- `estimate_hash`, `estimate_key`: ceist faoi mhionmheas minicíochta reatha aonair.
- `estimate_batch`: ceist mhaistithe ar an mbealach ilchríochta faoi mhionmheas minicíochta réamhfhhréamh dhá ghearradh trasnúil.
- `admit_hash`, `admit_key`: tabhair fíor ar ais nuair atá minicíocht an tionscnaimh níos airde go díreach ná an einté atá á scaipeadh.
- `reset`: leathnó na gcuntairí dráicheadh go hiomlán le horduithe veictrúla, glan scagadán an fhogaitóra go nialas agus leathnó an chuntair samplála.
- `clear`: glan an dráicheadh, scagadán an fhogaitóra agus an cuntair samplála go nialas.
- `memory_bytes`: tabhair slíodh báite de mheabhair ghearnáin a úsáideann an dráicheadh agus bufráin an fhogaitóra ar ais.

## Príomhphointí an Dealraíochta

- Úsáidtear cuntairí sáthaigh ceithre bhit do chuntas minicíochta, le teorainn uachtarach seasta de cúig ar a shé, chun monaipoibh fhadtéarmach eochra teo a chosc agus líon ba cheart mheabhair a choinneáil.
- Pacálaítear ceithre shraith cuntairí laistigh gach bloic ocht bháite, agus tagann ceist agus nuashonrú aonair isteach sa líne ghearrthaisce chéanna, ag cur sraith bhailí de bháite le feiceáil taobh amuigh chun cabhrú leis an leathnú veictrúil.
- Dún an scagadán fogaitóra eochra atá le feiceáil ar dtús, chun cosc a chur ar dháta scana aonuaire an phríomhdhráicheadh a ghalrú, agus glanóidh sé go nialas go comhionann le leathnú.
- Tugtar an tréith `std` ar oscailt go réamhshocraithe chun tacar ordú veictrúil a aireamh go dinimiciúil; nuair a dhíbrítear an tréith réamhshocraithe, titear ar shlabhaird scalach shábháilte gan choinne, le hoiriúnú iomlán do chomhchaite gan leabharlann chaighdeánach.
