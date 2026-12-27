# tinylfu

Chujio cha idhini ya masafa ya TinyLFU chenye kumbukumbu isiyobadilika, kilichojengwa kwenye mchoro wa idadi ya chini, chujio cha Bloom cha mlinzi na kutulia kwa nusu kwa awamu; linazuia trafiki ya uchunguzi wa mara moja kwa gharama ndogo kabisa ya kumbukumbu, na kuboisha kiwango cha kufanana cha kumbukumbu.

Inaruhusu matumizi mazingira yasiyokuwa na maktaba ya msingi; kutulia kwa nusu na kufuta huchepeshwa kwa maamuli ya vekta ya [fearless_simd](https://crates.io/crates/fearless_simd), hesi ya funguo ya asili inatolewa na [ihash](https://crates.io/crates/ihash), na kodi isiyo salama sifuri katika mchakato mzima.

${ ./bench.md }

## Uonyeshaji wa matumizi

```rust
use tinylfu::TinyLfu;

fn main() {
  // Anza chujio kwa vitu vya maingiliano takriban 1024.
  let mut filter = TinyLfu::new(1024);

  // Rejelesha funguo za joto mara nyingi, funguo za baridi mara moja tu.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Uliza takwimu ya masafa ya kipande kimoja.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Idhinisha tu wakati msingi wa masafa unavuka kikomo cha vitu vilivyotikishwa.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Rejelesha kwa kundi na kuuliza kwa kundi funguo zilizoheshwa awali.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Gawa mchoro kwa nusu kwa maamuli ya vekta na ufute chujio cha mlinzi.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Maelezo ya kingero

- `TinyLfu::new`: Inahesabu kiotomatiki upana wa mchoro, upana wa bit za mlinzi na mpaka wa kutulia kwa nusu kulingana na ukubwa unaotarajiwa wa funguo za joto.
- `TinyLfu::with_params`: Inaamua wazi upana wa mchoro, upana wa bit za mlinzi na mpaka wa kutulia; ikikamilisha kiotomatiki mpango wa pili na kudhibiti usalama wa thamani sifuri au vigezo vidogo sana; upana wa bit za mlinzi ukiwa sifuri, kuchuja cha mlinzi hukuzwa, mpaka ukiwa sifuri kutulia kwa nusu kwa utaratibu hukwima.
- `record_hash`, `record_key`: Inarejesha tembeleo la mara moja na kurudisha takwimu ya masafa ya sasa baada ya kutosha.
- `record_batch`: Inarejesha funguo zilizoheshwa awali kwa kundi, ikikwenda njia ya haraka ya mstari katika sehemu zisizogusa mwindwa wa kutulia.
- `estimate_hash`, `estimate_key`: Inauliza takwimu ya masafa ya sasa ya kipande kimoja.
- `estimate_batch`: Inauliza kwa mstari takwimu ya masafa ya sufia ya maingiliano ya sehemu mbili kwa kundi.
- `admit_hash`, `admit_key`: Inarudisha kweli wakati msingi wa masafa unavuka kikomo cha vitu vilivyotikishwa.
- `reset`: Inatumia maamuli ya vekta kupunguza visomaji vya mchoro kwa nusu, kufuta chujio cha mlinzi na kupunguza idadi ya mifumo kwa nusu.
- `clear`: Inafuta mchoro, chujio cha mlinzi na idadi ya mifumo.
- `memory_bytes`: Inarudisha idadi ya baiti za kumbukumbu ya mteremko zinazochukuliwa na mchoro na mbofuo ya mlinzi.

## Vikwazo muhimu vya muundo

- Kuhesabu masafa kinatumia visomaji vya awamu vilivyo weka ukomo, kwa mpango wa pili na vikao vinne; mpaka imewekwa kumi na tano, kuzuia funguo za joto kuchukua nafasi kwa muda mrefu na kuhakikisha matumizi ya kumbukumbu yakiwa ndogo kabisa.
- Kwenye kila sehemu ya baiti nane, visomaji vinne vinafungwa pamoja; uchunguzi mmoja na kubadilisha vinaunda kwenye mstari mmoja wa kumbukumbu, wakati huowasasisha mpanga wa baiti zinazofuata nje ili kufaa kwa kutulia kwa nusu kwa vekta.
- Chujio cha mlinzi kinazuia funguo zinazotoa mara ya kwanza, kizuia tafti ya uchunguzi wa mara moja kucha mchoro mkuu; wakati wa kutulia kwa nusu hufutwa sawa.
- Kipengele cha `std` kinawashwa kwa chaguo-msingi ili kuchunguza seti ya maamuli ya vekta kwa utaratibu; kikiachwa kuzaliwa kwa chaguo-msingi, inarejea kwenye njia ya msingi ya salama kabisa, na inalingana kikamilifu na mazingira yasiyokuwa na maktaba ya msingi.
