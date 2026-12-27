# size_lru

Cacheáil rudaí de mhéid athraitheach de réir buiséad beart. Tugann LHD tosaíocht do dhíchur iontrálacha a bhfuil líon buailte ionchais in aghaidh an bhirt níos ísle acu, bunaithe ar an eatramh rochtana is déanaí agus ar stair na mbuailte.

Féadfaidh stóras réad é a úsáid chun meiteashonraí nó blúirí te a chacheáil. Ba cheart leagan an ruda agus suíomh an bhluí a bheith san eochair chache, chun ábhar sean a léamh tar éis forscríofa a sheachaint.

## Úsáid

Feiceann tú an cód iomlán in oibríocht in [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Is féidir an luach atá le baint a léamh roimh dhíchur
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("díchur key={key} val={val}");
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

  // Ansin scríobh iontráil eile chun díchur a spreagadh
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Paraiméadar méide

Is é `size` de chuid `set` líon na mbeart a thógann an luach féin. Cuireann an cache costas seasta `ENTRY_OVERHEAD` (96 beart) le gach taifead go huathoibríoch agus áirítear é sa bhuiséad.

Ní scríobhtar taifead amháin, mar aon leis an gcostas, má sháraíonn sé an buiséad. Má tá an eochair ann cheana féin, baintear an tseaniontráil agus spreagtar an t-aisghlao.

Ní chuireann an buiséad srian ach ar shuim chuntasaithe na n-iontrálacha. Déanann spás in áirithe an choimeádáin, táblaí staitistice agus leithdháiltí carntha neamhdhearbhaithe difir don úsáid iarbhír chuimhne. Nuair a chacheáiltear rudaí móra is féidir muirear de réir blúirí a ghearradh, chun gan fad atá thar raon `u32` a ghearradh.

## Aisghlao díchur

Spreagtar `OnRm` roimh bhaint nó roimh dhíchur, agus is féidir an luach atá le baint a léamh trí `cache.peek(key)`. Ní fhaigheann an t-aisghlao ach tagairt inléite don chache agus ní féidir leis staid an chache a athrú. Ní spreagtar an t-aisghlao le forscríobh a théann faoin mbuiséad.

Nuair nach bhfuil gá le haisghlao, úsáid `Lhd::new(max)`; ní dhéanann an t-aisghlao réamhshocraithe `NoOnRm` aon rud breise.

## Comhéadan

- `Lhd::new(max)`: cruthaíonn sé cache le buiséad beart sonraithe.
- `Lhd::with_on_rm(max, on_rm)`: cruthaíonn sé cache le haisghlao bainte.
- `get(&mut self, key)`: léann sé luach agus nuashonraíonn sé staitisticí buailte.
- `peek(&self, key)`: léann sé luach gan staitisticí buailte a nuashonrú.
- Scríobh nó nuashonraigh iontráil; díbritear í nuair a sháraítear an buiséad.
- Scrios de réir eochrach.
- `size(&self)`、`max(&self)`、`set_max(&mut self, max)`、`len(&self)`、`is_empty(&self)`：Féach ar an mbuiséad beart nó coigeartaigh go dinimiciúil é (nuair a laghdaítear é, díbritear láithreach de réir LHD agus spreagtar `OnRm`); féach ar líon na n-iontrálacha agus ar an bhfuil sé folamh.
- Sampláil cuimhne saor tras-ardáin (Linux: cgroup v2 agus `/proc/meminfo` le chéile; macOS: léann sé `host_statistics64`) agus rialtóir toillimhe oiriúnaigh le clampáil teorainneacha uachtair/íochtair, dáileadh cothrom ar na sleacha agus frithsciodadh histéirise.
- Comhéadan taisce ginearálta; tá `Lhd` agus `NoCache` araon curtha i bhfeidhm.
- Taisce neamhní; is féidir an taisce a mhúchadh i gcód ginearálta nó í a úsáid mar bhunlíne.
- ENTRY_OVERHEAD: Tairiseach forchostais sheasta in aghaidh gach taifid.

## Dearadh

- Deighiltear meiteashonraí te ó phálaí fuara. Nuair a dhíbrítear trí shampláil ní scanntar ach an eagar meiteashonraí 16 bheart ar fhad, rud a laghdaíonn sciortóidí líne taisce.
- Pacálann an t-innéacs hais 32 giotán agus sliotán 32 giotán in aon `u64` amháin; ní choimeádtear an eochair ach sa phál, rud a sheachnaíonn clónú dúbailte. Cuardach líneach le scriosadh trí aistriú ar gcúl, gan charnadh tuamaí.
- Coimeádann an pál luach haise na heochrach, mar sin ní gá an cosán réada a athscanadh nuair a dhíbrítear iontráil nó a aistrítear ceann ag an deireadh.
- Ar fhuar-thosú, roinntear tábla dlúis inléite amháin. Leithdháiltear eagair buailte, díbeartha agus dlúis de réir mar is gá do gach aicme aoise. Ní phróiseálann an lobhadh tréimhsiúil ach na haicmí atá cumasaithe.
- I gcás taisce beag, déantar na hiarrthóirí a thrasnú; i gcás taisce mór, sampláiltear go randamach, agus déantar 256 iontráil ar a mhéad a chur i gcomparáid. Is féidir stopadh chomh luath agus a bhítear le dlús náid. Nuair a mhéadaítear iontráil atá ann cheana, baintear í as an tsraith iarrthóirí ar dtús chun nach ndíbrítear láithreach í.

## Castacht

Nuair a bhíonn dáileadh haise cothrom agus fad na heochrach seasta, is é O(1) an t-am ionchais le haghaidh cuardaigh agus scriosta. Díbríonn scríobh amháin e iontráil, agus is é O(1 + e) an t-am amúchta ionchais. I gcás eochracha fada ní mór costas haiseála agus comparáide a chur san áireamh freisin, agus téann aisghlaoithe, scriosta agus nuashonruithe staitistice tréimhsiúla i bhfeidhm ar mhoill na hoibríochta aonair.

Tá an spás a úsáideann na heagair leanúnacha agus an t-innéacs comhréireach le líon buaic na n-iontrálach go stairiúil; coimeádtear an acmhainn tar éis scriosta. Gabhann gach eagar staitistice 16 KiB, agus nuair a chumasáitear iad go léir is é 672 KiB an t-iomlán in aghaidh gach sampla.

Úsáideann sé [fastrand](https://crates.io/crates/fastrand) le haghaidh samplála agus [ihash](https://crates.io/crates/ihash) le haghaidh haiseála.

## Cúlra

Sa bhliain 1966, mhol László Bélády an straitéis díbeartha taisce optamach MIN/OPT: díbir an iontráil ar a dtabharfar cuairt is déanaí sa todhchaí. Teastaíonn réamh-eolas faoi iarratais na todhchaí ón straitéis seo, mar sin ní féidir í a chur i bhfeidhm go díreach.

Sa bhliain 2018, d'fhoilsigh Nathan Beckmann agus daoine eile in NSDI [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), a mhúnlaíonn díbirt na taisce mar fhadhb optamaithe chun an líon buailte a uasmhéadú faoi chuimhne sheasta: úsáidtear cuairt stairiúla chun an líon buailte ionchais a mheas, ansin roinntear é ar mhéid na hiontrála chun dlús buailte a fháil, agus roghnaítear an sprioc díbeartha dá réir.
