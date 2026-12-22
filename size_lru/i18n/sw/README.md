# size_lru

Hifadhi vitu vya urefu unaobadilika kwenye kashati kwa bajeti ya baiti. Kwa kuzingatia vipindi vya hivi karibuni vya ufikiaji na historia ya mapigo, LHD hupendelea kuondoa vipande vyenye idadi ndogo ya mapigo yanayotarajiwa kwa kila baiti.

Hifadhi ya vitu inaweza kutumiwa kuhifadhi metadeta au vipande vinavyotumiwa sana. Ufunguo wa kashati unapaswa kujumuisha toleo la kitu na mahali pa kipande ili kuepuka kusoma maudhui ya zamani baada ya kuandika kwa kuzibua.

## Matumizi

Kwa msimbo kamili unaoweza kutekelezwa, tazama [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // Kabla ya kuondoa, thamani inayokaribia kuondolewa inaweza kusomwa
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Kuondoa key={key} val={val}");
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

  // Kisha andika rekodi nyingine ili kuzindua uondoaji
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Vigezo vya ukubwa

`size` ya `set` inawakilisha idadi ya baiti zinazotumiwa na thamani yenyewe. Kashati huongeza kiotomatiki gharama thabiti ya `ENTRY_OVERHEAD` (baiti 96) kwa kila rekodi na kuingiza hiyo kwenye bajeti.

Rekodi moja pamoja na gharama zake haiondolewi kwenye kashati ikiwa inazidi bajeti. Ikiwa ufunguo huo tayari ulipo, rekodi ya zamani huondolewa na kuzindua kauli ya kurejea.

Bajeti huweka kikomo tu kwenye jumla ya hesabu ya vipande. Nafasi iliyohifadhiwa na chombo, takwimu za ufuatiliaji na ugawaji wa heap usiotangazwa huathiri matumizi halisi ya kumbukumbu. Unapohifadhi vitu vikubwa, unaweza kuhesabu kwa vipande ili kuepuka kukata urefu unaozidi kikomo cha `u32`.

## Kauli za kurejea za uondoaji

`OnRm` huzinduliwa kabla ya kufuta au kuondoa, na thamani inayokaribia kuondolewa inaweza kusomwa kwa kutumia `cache.peek(key)`. Kauli ya kurejea hupata tu marejeo ya kashati ya kusoma tu na haiwezi kubadilisha hali ya kashati. Uandikaji unaozibua ambao bado unaweza kuingia hauzindui kauli ya kurejea.

Ikiwa hakuna kauli ya kurejea inayohitajika, tumia `Lhd::new(max)`; kauli ya kurejea ya kawaida `NoOnRm` haifanyi hatua zozote za ziada.

## Vizio

- `Lhd::new(max)`: Huanzisha kashati yenye bajeti iliyowekwa ya baiti.
- `Lhd::with_on_rm(max, on_rm)`: Huanzisha kashati yenye kauli ya kurejea ya uondoaji.
- `get(&mut self, key)`: Husoma thamani na kusasisha takwimu za mapigo.
- `peek(&self, key)`: Husoma thamani bila kusasisha takwimu za mapigo.
- `set(&mut self, key, val, size)`: Huandika au husasisha kipande; ikiwa inazidi bajeti, huondoa vipande.
- `rm(&mut self, key)`: Hufuta kipande kwa kutumia ufunguo.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: Huchunguza au hubadilisha bajeti ya baiti kwa wakati halisi (ikiwa bajeti inapunguzwa, uondoaji wa LHD hufanywa mara moja na kuzindua `OnRm`), huchunguza idadi ya vipande na kama kashati ni tupu.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: Huchukuni sampuli ya kumbukumbu isiyo na matumizi katika majukwaa mbalimbali (Linux huchanganua kwa pamoja cgroup v2 na `/proc/meminfo`, huku macOS ikisoma `host_statistics64`), pamoja na kidhibiti cha kubadilisha ukubwa kiotomatiki chenye mipaka ya chini na juu, ugawaji sawa wa vipande na ulinzi dhidi ya mabadiliko ya mara kwa mara kutokana na kuchelewa.
- `SizeLru`: Kiwango cha jumla cha kashati; `Lhd` na `NoCache` zote zimekichimbia.
- `NoCache`: Kashati isiyo na shughuli; inaweza kutumiwa kuzima kashati katika msimbo wa kijenera au kutumiwa kama kigezo cha msingi.
- `ENTRY_OVERHEAD`: Thabiti ya gharama zisizobadilika kwa kila rekodi.

## Muundo

- Metadeta inayotumiwa sana hutenganishwa na data inayotumiwa mara chache. Wakati wa kuchukuni sampuli ya uondoaji, ni orodha ya metadeta yenye vipande vya baiti 16 pekee inayosogelewa, hivyo kupunguza mapungufu ya mstari wa kashati.
- Fahirisi hupanga hashi ya biti 32 na nafasi ya biti 32 ndani ya `u64` moja; ufunguo huhifadhiwa katika data pekee ili kuepuka kunakili tena. Utafiti wa mstari pamoja na uondoaji kwa kuhamisha vipande nyuma huzuia mkusanyiko wa alama za mazishi.
- Data huhifadhi thamani ya hashi ya ufunguo, hivyo hakuna haja ya kusogelea tena njia ya vitu wakati wa kuondoa au kuhamisha kipande cha mwisho.
- Uanzishaji wa baridi hutumia kwa pamoja jedwali la msongamano la kusoma tu. Aina mbalimbali za umri hupata orodha za mapigo, uondoaji na msongamano kadiri zinavyohitajika. Upunguzaji wa kipindi hushughulikia tu aina zilizoamilishwa.
- Kwa kashati ndogo, vipande vinavyoweza kuchaguliwa huvutiwa kwa mpangilio; kwa kashati kubwa, sampuli hutolewa nasibu, huku vipande visivyozidi 256 vikilinganishwa. Ikiwa msongamano wa sifuri unapatikana, mchakato unaweza kukoma. Wakati wa kuongeza ukubwa wa kipande kilichopo, hakihamishwi kwanza kutoka kwenye orodha ya wagombea ili kuepuka kuondolewa mara moja.

## Ugumu

Ikiwa hashi imesambazwa kwa usawa na urefu wa ufunguo ni thabiti, muda unaotarajiwa wa utafutaji na uondoaji ni O(1). Ikiwa uandikaji mmoja huondoa vipande e, muda unaotarajiwa uliosambazwa ni O(1 + e). Ufunguo mrefu pia unahitaji kuzingatia gharama za kuhesabu hashi na kulinganisha; kauli za kurejea, uharibifu na masasisho ya takwimu za kipindi pia huathiri ucheleweshaji wa kila shughuli.

Nafasi inayotumiwa na orodha na fahirisi zinazofuatana ni sawa na idadi ya juu kabisa ya vipande katika historia; nafasi hiyo hubaki hata baada ya uondoaji. Kila orodha ya takwimu hutumia 16 KiB, hivyo ikiwa zote zimeamilishwa, kila mfano hutumia jumla ya 672 KiB.

Inategemea [fastrand](https://crates.io/crates/fastrand) kwa uchukuzi wa sampuli na [ihash](https://crates.io/crates/ihash) kwa kukokotoa hashi.

## Historia

Mwaka 1966, László Bélády alipendekeza mkakati bora wa uondoaji wa kashati, MIN/OPT: kuondoa kipande ambacho kitatumiwa mara ya mwisho siku zijazo. Mkakati huu unahitaji kujua maombi ya siku zijazo, hivyo hauwezi kutekelezwa moja kwa moja.

Mwaka 2018, Nathan Beckmann na wenzake walichapisha [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) katika NSDI. Walifafanua uondoaji wa kashati kuwa tatizo la uboreshaji la kuongeza idadi ya mapigo chini ya kumbukumbu thabiti. Walitumia historia ya ufikiaji kukadiria idadi ya mapigo inayotarajiwa, kisha wakagawanya kwa ukubwa wa kipande ili kupata msongamano wa mapigo, na kuchagua kipande cha kuondoa kwa kuzingatia hiyo thamani.
