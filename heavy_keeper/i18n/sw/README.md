# heavy_keeper

Kifuatilizi cha hotkey cha kudumu kwenye kumbukumbu kwa mazingira ya `no_std`, kinachotekeleza algoritimu ya upunguzaji wa kielelezo ya HeavyKeeper.

Huhifadhi alama za kidijitali na hesabu katika jedwali la SoA lenye ukubwa thabiti, huku likitumia minyororo midogo yenye kikomo kudumisha Top-K; hotkey baridi huandikwa kwa mgawanyo sifuri wa minyororo.

Inaunga mkono kuongeza kasi ya upunguzaji wa jumla na ukadiriaji wa jumla kupitia [fearless_simd](https://crates.io/crates/fearless_simd), huku ukokotoaji wa hashi ukitumia [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Sifa

- Matumizi ya kumbukumbu yaliyotulia: Jedwali la vifundo huhifadhiwa kwa kutenganisha `fp_li` na `count_li`; uwezo wa jedwali na nafasi za Top-K huamuliwa wakati wa kuundwa
- Upunguzaji wa kielelezo: Huhesabu uwezekano wa upunguzaji kwa kutumia meza ya kutafutia yenye thamani zilizowekwa wakati wa kutungwa; ina chanzo cha ndani cha nasibu bandia cha `xorshift64*` kilicho na uhakika, na hakuna operesheni za nukta-safiri wakati wa utekelezaji
- Mgawanyo sifuri kwa hotkey baridi: Nakala ya baiti za hotkey hupangwa tu wakati hotkey inapovuka au kubadilisha minyororo midogo yenye kikomo
- Uwezeshaji wa vekta unaoweza kuhamishwa: Hutekeleza upunguzaji wa nusu-maisha wa jumla na ukadiriaji wa marudio ya jumla kupitia `fearless_simd`; wakati `std` imezimwa, hurejea kiotomatiki kwenye utekelezaji wa skalari
- Hakuna msimbo usio salama: Uliandikwa kwa Rust salama kabisa; vigezo vya mipaka ya hitilafu huvikwa kiotomatiki, na hakuna paniki inayozushwa

## Onyesho la matumizi

```rust
use heavy_keeper::HeavyKeeper;

fn main() {
  let mut tracker = HeavyKeeper::with_k(3);

  for _ in 0..50 {
    tracker.record(b"hot:home");
  }
  for _ in 0..30 {
    tracker.record(b"hot:search");
  }
  for _ in 0..15 {
    tracker.record(b"hot:profile");
  }
  for i in 0..200u32 {
    let key = format!("cold:{i}");
    tracker.record(key.as_bytes());
  }

  // Toa uwezo thabiti wa jedwali, kizingiti cha minyororo midogo, na thamani ya ukadiriaji ya hotkey moja
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Kadiria kwa jumla seti ya hashi zilizokokotolewa mapema
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Toa hotkey kwa mpangilio wa kupungua wa hesabu
  println!("top_li        : {:?}", tracker.top_li());

  // Punguza nusu-maisha kwa ujumla, kisha safisha na kuzitumia tena
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Maelezo ya kiolesura

- `HeavyKeeper::new(k, width, depth)`: Huunda kifuatilizi chenye kikomo cha Top-K, upana wa vifundo na idadi ya mistari uliowekwa; upana na idadi ya mistari huvikwa kiotomatiki, huku upana ukizungushwa juu hadi kuwa nguvu ya mbili
- `HeavyKeeper::with_k(k)`: Huunda kifuatilizi kwa kutumia usanidi wa kawaida wa kukaa wa L1
- `record(key)`: Hukokotoa hashi na kurekodi kutokea kwa hotkey mara moja, kisha hurudisha marudio yaliyokadiriwa kwa sasa
- `record_with_hash(hash, key)`: Hurekodi kutokea kwa hotkey kwa kutumia hashi iliyokokotolewa mapema; hufikia minyororo midogo ya ukingo mdogo tu wakati inapoweza kuingia kwenye Top-K
- `record_hash(hash)`: Huisasisha tu hesabu za jedwali la vifundo, bila kugusa minyororo midogo ya Top-K
- `estimate(key)`: Hurudisha marudio yaliyokadiriwa kwa sasa ya hotkey
- `estimate_hash(hash)`: Hurudisha marudio yaliyokadiriwa kwa kutumia hashi iliyokokotolewa mapema
- `estimate_batch(hash_li, out)`: Hutekeleza ukadiriaji wa vekta wa marudio ya hashi katika masafa ya viambajengo vya pamoja
- `decay_all()`: Hutumia `fearless_simd` kuhamisha hesabu za vifundo na Top-K kulia mara mbili kwa ujumla, na kuondoa vipande vilivyopungua hadi sifuri
- `decay_all_scalar()`: Utekelezaji wa marejeo wa skalari wa upunguzaji wa nusu-maisha kwa ujumla, unaotumiwa kwa ulinganisho na uthibitishaji
- `top_li()`: Hurudisha sehemu ya hotkey zilizopangwa kwa mpangilio wa kupungua wa marudio yaliyokadiriwa pamoja na hesabu zao
- `min_top_count()`: Hurudisha hesabu ndogo zaidi ya minyororo midogo ya Top-K iliyojazwa kabisa; iwapo haijajazwa au kikomo ni sifuri, hurudisha sifuri
- `clear()`: Husafisha jedwali la vifundo, Top-K, na hali ya chanzo cha nasibu
- `memory_bytes()`: Hurudisha uwezo thabiti wa baiti wa jedwali la vifundo na nafasi za Top-K, bila kujumuisha baiti za urefu unaobadilika za hotkey zilizohifadhiwa tayari
