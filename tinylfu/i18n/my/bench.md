## စွမ်းဆောင်ရည် အကဲခတ်မှု

အကဲခတ်မှုပတ်ဝန်းကျင်မှာ Apple M2 Max ကို အသုံးပြုထားပြီး `bench` ကွန်ဖီဂျာဖိုင် (full link ဖွင့်ထားသောအခါ အကောင်းဆုံးပြုလုပ်ထား) ဖြင့် လက်တွေ့စမ်းသပ်ထားသည်။ လမ်းကြောင်းအားလုံးကို deterministic result check ဖြင့် fingerprint တစ်ထပ်တည်းဖြစ်ကြောင်း အတည်ပြုထားသည်။

- `record_hash`：8.24 ns/op၊ throughput 121.40 M op/s
- `estimate_hash`：4.75 ns/op၊ throughput 210.72 M op/s
- `admit_hash`：8.46 ns/op၊ throughput 118.20 M op/s
- `estimate_batch`：3.08 ns/op၊ throughput 324.28 M op/s
- `reset` vector လမ်းကြောင်း：3310.53 ns/op
- `reset` scalar လမ်းကြောင်း：3366.95 ns/op (1.02 ဆခန့် မြင့်တက်မှုရှိပြီး၊ အဓိကအားဖြင့် memory write bandwidth ကြောင့် ကန့်သတ်ခံရသည်)
- တည်ငြိမ်သော memory footprint：196608 B
