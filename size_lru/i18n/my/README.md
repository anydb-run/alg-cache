# size_lru

ဘိုက်ဘတ်ဂျက်အလိုက် အရှည်ပြောင်းနိုင်သော အရာဝတ္ထုများကို ကက်ရှ်လုပ်သည်။ LHD သည် မကြာသေးမီက ဝင်ရောက်မှုကြားကာလနှင့် သမိုင်းဝင်ဟစ်အခြေအနေများအပေါ် အခြေခံ၍ တစ်ဘိုက်လျှင် မျှော်မှန်းဟစ်အရေအတွက် နည်းသော entry များကို ဦးစားပေး ဖယ်ရှားသည်။

Object storage သည် metadata များ သို့မဟုတ် hotspot shard များကို ကက်ရှ်လုပ်ရန် ၎င်းကို အသုံးပြုနိုင်သည်။ ကက်ရှ်ကီးတွင် object version နှင့် shard တည်နေရာပါဝင်သင့်ပြီး overwrite လုပ်ပြီးနောက် အဟောင်းအကြောင်းအရာကို ဖတ်မိခြင်းမှ ရှောင်ရှားသင့်သည်။

## အသုံးပြုခြင်း

အပြည့်အစုံ အလုပ်လုပ်နိုင်သော code ကို [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs) တွင် ကြည့်ပါ။

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // ဖယ်ရှားခြင်းမပြုမီ ဖယ်ရှားတော့မည့်တန်ဖိုးကို ဖတ်နိုင်သည်
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("ဖယ်ရှားသည် key={key} val={val}");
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

  // ထို့နောက် ဖယ်ရှားမှုကို ဖြစ်ပေါ်စေရန် တစ်ခုထပ်ရေးပါ
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## အရွယ်အစား ပါရာမီတာ

`set` ၏ `size` သည် တန်ဖိုးကိုယ်တိုင် အသုံးပြုသော ဘိုက်အရေအတွက်ကို ဖော်ပြသည်။ ကက်ရှ်သည် မှတ်တမ်းတစ်ခုစီအတွက် `ENTRY_OVERHEAD` (96 ဘိုက်) ပုံသေကုန်ကျစရိတ်ကို အလိုအလျောက် ထည့်ပြီး ဘတ်ဂျက်ထဲ ထည့်တွက်သည်။

မှတ်တမ်းတစ်ခုတည်းနှင့် ၎င်း၏ကုန်ကျစရိတ်သည် ဘတ်ဂျက်ထက်ကျော်လွန်ပါက ရေးသွင်းမည်မဟုတ်ပါ။ ထိုကီးရှိပြီးသားဖြစ်ပါက entry အဟောင်းကို ဖယ်ရှားပြီး callback ကို ဖြစ်ပေါ်စေသည်။

ဘတ်ဂျက်သည် entry စာရင်းသွင်းမှု စုစုပေါင်းကိုသာ ကန့်သတ်သည်။ ကွန်တိန်နာ၏ ကြိုတင်နေရာချထားမှု၊ စာရင်းဇယားနှင့် မကြေညာထားသော heap ခွဲဝေမှုများသည် အမှန်တကယ် memory အသုံးပြုမှုကို သက်ရောက်စေသည်။ အရာဝတ္ထုကြီးများကို ကက်ရှ်လုပ်သောအခါ shard အလိုက် တွက်ချက်နိုင်ပြီး `u32` ထက်ကျော်လွန်သော အရှည်များကို ဖြတ်တောက်ခြင်းမှ ရှောင်ရှားနိုင်သည်။

## ဖယ်ရှားမှု callback

`OnRm` သည် ဖျက်ခြင်း သို့မဟုတ် ဖယ်ရှားခြင်းမပြုမီ ဖြစ်ပေါ်ပြီး `cache.peek(key)` ဖြင့် ဖယ်ရှားတော့မည့်တန်ဖိုးကို ဖတ်နိုင်သည်။ callback သည် ဖတ်ရှုရန်သာ ခွင့်ပြုထားသော cache reference ကိုသာ ရရှိပြီး cache အခြေအနေကို ပြောင်းလဲ၍မရပါ။ ဘတ်ဂျက်အတွင်း ထည့်သွင်းနိုင်သော overwrite သည် callback ကို မဖြစ်ပေါ်စေပါ။

callback မလိုအပ်ပါက `Lhd::new(max)` ကို အသုံးပြုပါ။ မူလ callback ဖြစ်သော `NoOnRm` သည် အပိုလုပ်ဆောင်မှု မဖြစ်ပေါ်စေပါ။

## အင်တာဖေ့စ်

- `Lhd::new(max)`： သတ်မှတ်ထားသော ဘိုက်ဘတ်ဂျက်ရှိ ကက်ရှ်ကို ဖန်တီးသည်။
- `Lhd::with_on_rm(max, on_rm)`： ဖျက်ခြင်း callback ပါသော ကက်ရှ်ကို ဖန်တီးသည်။
- `get(&mut self, key)`： တန်ဖိုးကို ဖတ်ပြီး ဟစ်စာရင်းအင်းကို အပ်ဒိတ်လုပ်သည်။
- `peek(&self, key)`： တန်ဖိုးကို ဖတ်ပြီး ဟစ်စာရင်းအင်းကို အပ်ဒိတ်မလုပ်ပါ။
- `set(&mut self, key, val, size)` : မှတ်တမ်းကို ရေးသား သို့မဟုတ် update လုပ်သည်၊ budget ကျော်လွန်လျှင် evict လုပ်သည်။
- `rm(&mut self, key)` : key အလိုက် ဖျက်ရှင်းသည်။
- `size(&self)`၊ `max(&self)`၊ `set_max(&mut self, max)`၊ `len(&self)`၊ `is_empty(&self)` : byte budget ကို စစ်ဆေး သို့မဟုတ် dynamic adjust လုပ်သည် (shrink ချိန်တွင် LHD အရ ချက်ချင်း evict လုပ်ပြီး `OnRm` ကို trigger လုပ်သည်)၊ entry အရေအတွက်နှင့် empty ဖြစ်မဖြစ်ကို စစ်ဆေးသည်။
- `MemProbe`၊ `SysMemProbe`၊ `AdaptiveCfg`၊ `AdaptiveBudget` : cross-platform idle memory sampling (Linux တွင် cgroup v2 နှင့် `/proc/meminfo` ကို ပေါင်းစပ်သုံးပြီး၊ macOS တွင် `host_statistics64` ကို ဖတ်သည်) နှင့် upper/lower bound clamp၊ shard equal split၊ hysteresis debounce ပါဝင်သော adaptive sizing controller ဖြစ်သည်။
- `SizeLru` : generic cache interface ဖြစ်ပြီး၊ `Lhd` နှင့် `NoCache` နှစ်ခုလုံး implement လုပ်ပြီးဖြစ်သည်။
- `NoCache` : no-op cache ဖြစ်ပြီး၊ generic code တွင် cache ကို disable လုပ်ရန် သို့မဟုတ် baseline အဖြစ် သုံးနိုင်သည်။
- `ENTRY_OVERHEAD` : entry တစ်ခုလျှင် ကိန်းသေ overhead ဖြစ်သည်။

## ဒီဇိုင်း

- hot metadata နှင့် cold payload ကို ခြားထားသည်။ sampling eviction ချိန်တွင် ၁၆ byte entry ရှိ metadata array ကိုသာ scan လုပ်ခြင်းဖြင့် cache line miss ကို လျှော့ပါးစေသည်။
- index သည် ၃၂-bit hash နှင့် ၃၂-bit slot ကို `u64` တစ်ခုသို့ ပေါင်းထည့်ထားပြီး၊ key သည် payload တွင်သာ store လုပ်ထားသဖြင့် duplicate clone ကို ကာကွယ်သည်။ linear probing နှင့် back-shift deletion ပေါင်းစပ်ထားပြီး၊ tombstone အက်ကွဲမှု မရှိပါ။
- payload သည် key ၏ hash value ကို store လုပ်ထားသည်။ eviction နှင့် tail entry ကို shift လုပ်ချိန်တွင် object path ကို ပြန် scan လုပ်စရာ မလိုပါ။
- cold start တွင် read-only density table ကို မျှဝေသုံးသည်။ age class တစ်ခုစီအတွက် hit, eviction, density array ကို on-demand ချထားသည်။ periodic decay သည် enabled ဖြစ်သော class များကိုသာ လုပ်ဆောင်သည်။
- small cache တွင် candidates ကို traverse လုပ်ပြီး၊ large cache တွင် random sampling လုပ်သည်၊ အများဆုံး ၂၅၆ entry များကို compare လုပ်သည်။ zero density တွေ့လျှင် ချက်ချင်း ရပ်နိုင်သည်။ existing entry ကို expand လုပ်ချိန်တွင် ဦးစွာ candidate set မှ ထုတ်လိုက်ပြီး၊ ချက်ချင်း evict ခံရမှုကို ကာကွယ်သည်။

## Complexity

hash distribution ညီညာပြီး key length ကိန်းသေ ဖြစ်သည့်အခါ၊ lookup နှင့် delete ၏ expected time သည် O(1) ဖြစ်သည်။ write တစ်ကြိမ်တွင် e entries ကို evict လျှင် expected amortized time သည် O(1 + e) ဖြစ်သည်။ key အရှည်များတွင် hash နှင့် compare cost ကိုလည်း ထည့်တွက်ရပြီး၊ callback၊ destructor နှင့် periodic stats update သည် single-operation latency အပေါ် သက်ရောက်မှုရှိသည်။

contiguous array နှင့် index သုံးသော space သည် historical peak entry count နှင့် တိုက်ရိုက်သက်ဆိုင်ပြီး၊ delete ပြီးလျှင် capacity ကို ထားရှိသည်။ stats array တစ်ခုလျှင် ၁၆ KiB သုံးပြီး၊ အားလုံး enabled ဖြစ်ပါက instance တစ်ခုလျှင် စုစုပေါင်း ၆၇၂ KiB ဖြစ်သည်။

[fastrand](https://crates.io/crates/fastrand) ကို sampling အတွက် သုံးပြီး၊ [ihash](https://crates.io/crates/ihash) ကို hash တွက်ရန် သုံးသည်။

## နောက်ခံ

၁၉၆၆ ခုနှစ်တွင် László Bélády သည် optimal cache eviction strategy MIN/OPT ကို တင်ပြခဲ့သည် - future တွင် အနီးတစ်ခါ လာမည့် request ပြီးမှ ပိုမကြာမည့် entry ကို evict လုပ်သည်။ ဤ strategy သည် future requests များကို အစမှ သိရန် လိုသောကြောင့် တိုက်ရိုက် implement လုပ်၍ မရနိုင်ပါ။

၂၀၁၈ ခုနှစ်တွင် Nathan Beckmann နှင့် တစ်ဖက်အချင်း သုံးသပ်သူများက NSDI တွင် [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann) ကို ထုတ်ဝေခဲ့သည်။ cache eviction ကို fixed memory အတွင်း hit count အများဆုံး ဖြစ်အောင် optimize လုပ်ရန် modeling ပြုလုပ်ပြီး၊ historical access မှ expected hit count ကို ခန့်မှန်းကာ entry size ဖြင့် စားပြီး hit density ရှာပါသည်။ density အရ eviction target ကို ရွေးချယ်သည်။
