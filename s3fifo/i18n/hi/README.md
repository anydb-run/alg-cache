# s3fifo

बाइट वेट के आधार पर बिलिंग की जाने वाली, स्कैन-प्रदूषण-रोधी S3-FIFO सिंगल-थ्रेड मेमोरी कैश।

S3-FIFO के तीन-क्यू संरचना (small क्यू एक बार के क्रमिक स्कैन को सोखता है, main क्यू उच्च-आवृत्ति वाले हॉट आइटम बनाए रखता है, ghost क्यू small से हटाए गए सारांशों को रिकॉर्ड कर पुनः-पहुँच पर सीधे प्रमोशन सक्षम बनाता है) पर आधारित, यह लिखने और हटाने के दौरान कुल बाइट उपयोग को सख्ती से सीमा के भीतर रखता है। आंतरिक रूप से एकल हैश इंडेक्स, इनवेसिव डबल-लिंक्ड क्यू और स्लॉट पुन: उपयोग अपनाने से हॉट पाथ पर की क्लोनिंग और दोहरी हैश गणना टलती है।

## उपयोग का उदाहरण

```rust
use s3fifo::S3Fifo;

fn main() {
  // 1000 बाइट की अधिकतम सीमा वाला कैश बनाएँ (small क्यू लगभग 100 बाइट, main क्यू लगभग 900 बाइट)।
  let mut cache = S3Fifo::new(1000);

  // हॉट आइटम लिखें और get के माध्यम से पहुँच आवृत्ति बढ़ाएँ।
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek केवल मान पढ़ता है, पहुँच आवृत्ति नहीं बढ़ाता।
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // एक बार का क्रमिक स्कैन small क्यू को भरता है, main के हॉट आइटम को नहीं हटाता।
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // रनटाइम में बजट कम करें; सीमा से अधिक हिस्सा तुरंत नीति के अनुसार हटा दिया जाएगा।
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // आइटम को सक्रिय रूप से हटाएँ और कैश को साफ़ करें।
  let removed = cache.remove(&3);
  println!("removed key 3: {removed:?}");
  cache.clear();
  println!(
    "after clear -> empty: {}, used_byte: {}",
    cache.is_empty(),
    cache.used_byte()
  );
}
```

## इंटरफ़ेस विवरण

- `S3Fifo::new`: निर्दिष्ट अधिकतम बाइट बजट वाला कैश इंस्टेंस बनाता है (न्यूनतम सीमा 1 बाइट)।
- `max_byte` और `used_byte`: वर्तमान बजट सीमा और उपयोग किए गए बाइट की संख्या जाँचें।
- `len` और `is_empty`: वर्तमान में मौजूद आइटम की संख्या और खाली होने की स्थिति जाँचें।
- `set_max_byte`: बाइट बजट को गतिशील रूप से समायोजित करें और तुरंत सीमा से अधिक आइटम हटाएँ।
- `get` और `peek`: कैश मान पढ़ें; `get` आवृत्ति गणना बढ़ाता है, `peek` हटाने की स्थिति नहीं बदलता।
- `insert`: स्पष्ट `weight_byte` के अनुसार आइटम लिखें या ओवरराइट करें; एकल आइटम सीमा से अधिक होने पर पुरानी की हटा दी जाती है और `false` लौटाया जाता है।
- `remove` और `clear`: निर्दिष्ट की को हटाएँ और बाइट गणना मुक्त करें, या सभी आइटम और ghost रिकॉर्ड साफ़ करें।

## निर्भरताएँ

- [ihash](https://crates.io/crates/ihash)
