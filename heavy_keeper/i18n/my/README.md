# heavy_keeper

`no_std` ပတ်ဝန်းကျင်အတွက် မက်မိုရီအတွင်း အမြဲတည်ရှိသော hot key tracker ဖြစ်ပြီး HeavyKeeper exponential decay algorithm ကို အကောင်အထည်ဖော်ထားသည်။

အရွယ်အစားသတ်မှတ်ထားသော SoA bucket table တွင် fingerprint နှင့် count ကို သိမ်းဆည်းပြီး bounded min-heap ဖြင့် Top-K ကို ထိန်းသိမ်းကာ cold key ရေးသွင်းချက်များအတွက် heap allocation သုညဖြစ်သည်။

[fearless_simd](https://crates.io/crates/fearless_simd) မှတစ်ဆင့် batch decay နှင့် batch estimation များကို အရှိန်မြှင့်နိုင်ပြီး hash computation အတွက် [ihash](https://crates.io/crates/ihash) ကို အသုံးပြုသည်။

${ ./bench.md }

## လက္ခဏာများ

- မက်မိုရီသုံးစွဲမှုသတ်မှတ်ထားခြင်း: bucket table ကို `fp_li` နှင့် `count_li` အဖြစ် ခွဲခြားသိမ်းဆည်းထားပြီး table capacity နှင့် Top-K slots များကို ဖန်တီးချိန်တွင် သတ်မှတ်ထားသည်။
- Exponential decay: compile-time fixed-point lookup table ဖြင့် decay probability ကို တွက်ချက်ပြီး deterministic `xorshift64*` PRNG ကို အတွင်းပိုင်းတွင် ထည့်သွင်းထားသဖြင့် runtime တွင် floating-point operation မရှိပေ။
- Cold key allocation သုည: key သည် bounded min-heap ထဲသို့ ဝင်ရောက်သည့်အခါ သို့မဟုတ် အစားထိုးသည့်အခါသာ key byte copy ကို သတ်မှတ်သည်။
- Portable vectorization: `fearless_simd` မှတစ်ဆင့် batch half-life decay နှင့် batch frequency estimation များကို ဆောင်ရွက်ပြီး `std` ကို ပိတ်ထားသည့်အခါ scalar implementation သို့ အလိုအလျောက် ပြန်လည်သွားသည်။
- Unsafe code မည်သမျှမပါ: pure safe Rust ဖြင့် ရေးသားထားပြီး out-of-bounds parameter များကို အလိုအလျောက် clamp လုပ်ပြီး panic မဖြစ်ပေါ်စေပေ။

## အသုံးပြုမှုဥပမာ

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

  // Fixed table capacity, heap threshold နှင့် single-key estimate ကို ထုတ်ပြသည်။
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // ကြိုတင်တွက်ချက်ထားသော hash အစုတစ်ခုကို batch estimation လုပ်သည်။
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // count အရ ဆင်းသက်အစဉ်ဖြင့် hot key များကို ထုတ်ပြသည်။
  println!("top_li        : {:?}", tracker.top_li());

  // အားလုံးကို half-life decay လုပ်ပြီး clear လုပ်ကာ ပြန်အသုံးပြုရန် နေရာဖွင့်သည်။
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## API ရှင်းလင်းချက်

- `HeavyKeeper::new(k, width, depth)` သတ်မှတ် Top-K limit၊ bucket width နှင့် depth ကိုသုံး၍ tracker တစ်ခုကို ဖန်တီးသည်။ width နှင့် depth ကို ကိုယ်တိုင် clamp လုပ်ပြီး၊ width ကို 2 ၏ power ဖြစ်အောင် အထက်မှတ်ဖြင့် ညှိသည်။
- `HeavyKeeper::with_k(k)` default L1 resident setting ကိုသုံး၍ tracker ကို ဖန်တီးသည်။
- `record(key)` hash ကို တွက်ချက်ပြီး key မှာ တစ်ကြိမ် မှတ်တမ်းတင်ကာ၊ လက်ရှိ estimate ဖြစ်သော frequency ကို ပြန်ပေးသည်။
- `record_with_hash(hash, key)` တွက်ပြီးသော hash ကိုသုံး၍ key မှတ်တမ်းတင်သည်။ Top-K သို့ ဝင်နိုင်ခြေ ရှိမှသာ min-heap ကို access လုပ်သည်။
- `record_hash(hash)` bucket table ထဲရှိ count များကိုသာ update လုပ်ပြီး၊ Top-K heap ကို နှောင့်ရှောင်သည်။
- `estimate(key)` key ၏ လက်ရှိ estimate frequency ကို ပြန်ပေးသည်။
- `estimate_hash(hash)` တွက်ပြီးသော hash ကိုအခြေခံ၍ estimate frequency ကို ပြန်ပေးသည်။
- `estimate_batch(hash_li, out)` vectorized batch estimation ဖြင့် common prefix အပိုင်းအခြားအတွင်း hash frequency များကို တွက်ဆသည်။
- `decay_all()` `fearless_simd` ကိုသုံး၍ bucket counts နှင့် Top-K counts အားလုံးကို right-shift လုပ်၍ နှစ်ပုံတစ်ပုံသို့ လျှော့ချပြီး၊ သုညဖြစ်သွားသော item များကို ဖယ်ရှားသည်။
- `decay_all_scalar()` scalar reference implementation အဖြစ် overall halving ကို ပြုလုပ်ပြီး နှိုင်းယှဉ်စစ်ဆေးရန် သုံးသည်။
- `top_li()` estimate frequency အလိုက် descending စီ ရရှိသော hot key များ၏ slice နှင့် count များကို ပြန်ပေးသည်။
- `min_top_count()` ပြည့်ပြီးသော min-heap ၏ အနည်းဆုံး count ကို ပြန်ပေးသည်။ မပြည့်သေးပါက သို့မဟုတ် limit သုညဖြစ်ပါက သုည ပြန်ပေးသည်။
- `clear()` bucket table၊ Top-K နှင့် random source state များအားလုံးကို ဖယ်ရှားသည်။
- `memory_bytes()` bucket table နှင့် Top-K slot များ၏ fixed byte capacity ကို ပြန်ပေးသည်။ hot key များအတွက် reserve လုပ်ထားသော variable-length byte အကြောင်းအရာ မပါဝင်။
