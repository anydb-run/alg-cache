# tinylfu

မှတ်တမ်းပုံသေ TinyLFU ကြိမ်နှုန်းတက်ခွင့်စစ်ဆေးစက်။ Count-Min Sketch၊ Gatekeeper Bloom filter နှင့် ပုံမှန်လူနားလှန်သက်သာနည်းအပေါ်မူတည်၍ အလွန်နည်းသော မှတ်တမ်းသုံးမှုဖြင့် တစ်ကြိမ်စာရင်းလွှတ်စီးဆင်းမှုကိုပိတ်ဆို့ပြီး cache တက်ခွင့်နှုန်းကို မြှင့်တင်သည်။

စံနမူနာစာနယ်ဇာမပါဘတ်စ်တွင်လည်ပတ်နိုင်သည်။ လူနားလှန်သက်သာနှင့်သုတ်တင်ခြင်းကို [fearless_simd](https://crates.io/crates/fearless_simd) vector ညွှန်ကြားချက်ဖြင့်လျင်မြန်စွာလုပ်ဆောင်ပြီး မူရင်း key hash ကို [ihash](https://crates.io/crates/ihash) ကပေးဝန်သည်။ လုပ်ငန်းစဉ်တစ်လျှောက် unsafe code သုဓ္ဓာဖြစ်သည်။

${ ./bench.md }

## အသုံးပြုမှုနမူနာ

```rust
use tinylfu::TinyLfu;

fn main() {
  // ဝင်ခွင့်စစ်ဆေးစက်ကို active item ၁၀၂၄ လောက်အတွက်စတင်တင်ဆက်သည်။
  let mut filter = TinyLfu::new(1024);

  // hot key များကိုခဏခဏမှတ်တမ်းတင်ပြီး cold key ကိုတစ်ခါသာမှတ်တမ်းတင်သည်။
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // အချင်းတစ်ခု၏ကြိမ်နှုန်းခန့်မှန်းချင်းကိုရှာဖွေသည်။
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // candidate ကြိမ်နှုန်းလီထုတ်ခံရသူထက်တိတိကျကျမြင့်သာမှဝင်ခွင့်ပြုသည်။
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // pre-hash key များကို batch မှတ်တမ်းတင်ပြီး batch ရှာဖွေသည်။
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // vector ညွှန်ကြားချက်ဖြင့် sketch ကိုလူနားလှန်ပြီး Gatekeeper filter ကိုသုတ်တင်သည်။
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## interface နိရုတ်

- `TinyLfu::new` - hot key များ၏ခန့်မှန်းအရွယ်အစားအရ sketch အလားအမာ၊ Gatekeeper bit အကျယ်နှင့်လူနားလှန် threshold ကိုအလိုအလျောက်တွက်ချက်ပေးသည်။
- `TinyLfu::with_params` - sketch အလားအမာ၊ Gatekeeper bit အကျယ်နှင့် decay threshold ကိုတိုက်ရိုက်တွက်ချက်ပေးသည်။ ၂၏စွက်ကိန်းအဖြစ်အပေါ်သို့လွတ်ပြီး zero တန်ဖိုးသို့မဟုတ်အလွန်သေးသော parameter များကိုမသေစိတ်ဖြာစွာဖြေရှင်းသည်။ Gatekeeper bit အကျယ်သုဓ္ဓာဖြစ်ပါက Gatekeeper filter ကိုထပ်သုံးပြီး threshold သုဓ္ဓာဖြစ်ပါက auto halving ကိုရပ်တန့်သည်။
- `record_hash`၊ `record_key` - အသုံးပြုမှုတစ်ခါကိုမှတ်တမ်းတင်ပြီး saturated လက်ရှိကြိမ်နှုန်းခန့်မှန်းချင်းကိုပြန်ပေးသည်။
- `record_batch` - pre-hash key များကို batch မှတ်တမ်းတင်သည်။ decay window မရောက်သေးသော interval အတွင်းမှာ interleaved fast path ကိုသုံးသည်။
- `estimate_hash`၊ `estimate_key` - အချင်းတစ်ခု၏လက်ရှိကြိမ်နှုန်းခန့်မှန်းချင်းကိုရှာဖွေသည်။
- `estimate_batch` - interleaved နည်းဖြင့် slice နှစ်ခု၏မတူညီသော prefix frequency estimates များကို batch ရှာဖွေသည်။
- `admit_hash`၊ `admit_key` - candidate ကြိမ်နှုန်းလီထုတ်ခံရသူထက်တိတိကျကျမြင့်သာပါက true ပြန်ပေးသည်။
- `reset` - vector ညွှန်ကြားချက်ဖြင့် sketch counter များကိုသုဓ္ဓာလူနားလှန်ပြီး Gatekeeper filter ကိုသုတ်တင်၊ sample count ကိုလူနားလှန်သည်။
- `clear` - sketch၊ Gatekeeper filter နှင့် sample count များကိုသုတ်တင်သည်။
- `memory_bytes` - sketch နှင့် Gatekeeper buffer များသုံးထားသော heap memory byte နေရာကိုပြန်ပေးသည်။

## ဒီဇိုင်းအချက်အလက်

- ကြိမ်နှုန်းတွက်ချက်မှုအတွက် ၄-bit saturated counter ကိုအသုံးပြုပြီး အမြင့်ဆုံးတန်ဖိုးကို ၁၅ တွင်သတ်မှတ်ထားသည်။ hotspot key များရှည်ကြာစွာပိုင်စိုးမှုကိုကာကွယ်ကာ မှတ်တမ်းသုံးမှုကို အနည်းဆုံးဖြစ်အောင်ထိန်းသိမ်းသည်။
- byte ၈ ခုတိုင်းတွင် counter ၄ခုထည့်သိမ်းထားပြီး query တစ်ခါနှင့် update တစ်ခါနှစ်ခုစလုံး cache line တစ်ခုတည်းတွင်ဖြစ်ပျက်သည်။ vector halving နှင့်အညီ continuous byte array အဖြစ်ပြသထားသည်။
- Gatekeeper filter ကပထမအကြိမ်ပေါ်ပေါက်သော key များကိုပိတ်ဆို့ပြီးတစ်ကြိမ်စာရင်းလွှတ်ဒေတာဖြင့်မူလ sketch ကိုမရှုန့်စေရန်ကာကွယ်သည်။ halving လုပ်သည့်အခါတပြိုင်နက်သုတ်တင်သည်။
- default `std` feature ကိုဖွင့်ထားပြီး vector instruction set များကို dynamic ရှာဖွေသိရှိသည်။ default feature များကိုပိတ်လိုက်ပါက pure safe scalar path သို့ရောက်ပြီး no-std environment နှင့်အပြည့်အစုံဆက်စပ်နိုင်သည်။
