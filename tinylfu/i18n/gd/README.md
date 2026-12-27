# tinylfu

Filter cheadachaidh àireamhachd TinyLFU le cuimhne seasmhach, stèidhichte air sketch cunntas-ìosal, filter Blum an t-suid is crìonadh leathachadh cearcallach, a chuireas casg air trafaig sganadh aon-uair fo chosgais chùimhne fìor ìosal, ag àrdachadh ìre buairidh an chasan.

Taic ri ruith ann an àrainneachd gun lìbhrig stannardach; thèid crìonadh leathachadh is glanadh a luathachadh le stiùiridhean vector [fearless_simd](https://crates.io/crates/fearless_simd), is thèid haisean iuchair thùrail a sholbar le [ihash](https://crates.io/crates/ihash); gun chòd neo-saifearach a-riamh.

${ ./bench.md }

## Dearbhadh cleachdaidh

```rust
use tinylfu::TinyLfu;

fn main() {
  // Tòisich an filter le mu 1024 n-earrann beò.
  let mut filter = TinyLfu::new(1024);

  // Cunnt iuchraichean teth ioma-thursan, iuchraichean fuar aon thuras.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Faigh tuairim àireamhachd aon n-earrann.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Cheadaich a-mhàin nuair a tha àireamhachd an t-ianair nas àirde na n-earrann air a dhiùrtaich.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Cunntadh slighe is ceist slighe air iuchraichean ro-haiseach.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Leathach an sketch le stiùiridhean vector is glan an filter an t-suid.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Mìnichean eadar-aghaidh

- `TinyLfu::new`: Fhaighnich gu fèin-ghnàthach leud an sketch, leud bhitt an t-suid is ìre leathachadh a rèir meud nan iuchraichean teth a thathar a' dol an sàs.
- `TinyLfu::with_params`: Sònraich gu soilleir leud an sketch, leud bhitt an t-suid is ìre crìonaidh, a' cruinneachadh gu fèin-ghnàthach suas gu cumhachd dà is a' làimhseachadh luachan nollaig no paramadairean glè bheaga gu sàbhailte; leud bhitt an t-suid aig nollaig, sìovaidh an filter an t-suid; ìre aig nollaig, sgaoil leathachadh fèin-ghnàthach.
- `record_hash`, `record_key`: Cunnt aon thuras agus thill tuairim àireamhachd làithreach às dèidh sàthaidh.
- `record_batch`: Cunnt iuchraichean ro-haiseach ann an slighe, agus gabh an t-slighe luath eadar-ghluasadach ann an earrannan far nach eirich uinneag crìonaidh.
- `estimate_hash`, `estimate_key`: Faigh tuairim àireamhachd làithreach aon n-earrann.
- `estimate_batch`: Ceist tuairmean àireamhachd roimhean tarsainn dà sgearrann ann an dòigh eadar-ghluasadach.
- `admit_hash`, `admit_key`: Thill fìor nuair a tha àireamhachd an t-ianair nas àirde na n-earrann air a dhiùrtaich.
- `reset`: Leathach a h-uile cunntadair sa sketch le stiùiridhean vector, glan an filter an t-suid is leathach cunntadair samplaidh.
- `clear`: Glan an sketch, an filter an t-suid is cunntadair samplaidh.
- `memory_bytes`: Thill àireamh nan bhiotaan de chumhnag cuimhne pìon a tha an sketch is buffer an t-suid a' gabhail a' mhaireach.

## Prìomh phuingean dealbhaidh

- Bidh cunntadh àireamhachd a' cleachdadh cunntadairean sàthaidh ceithir bhitt, le cinn-uidhe sèanta aig còig deich, a' cur casg air iuchraichean teth a bhith a' gabhail monopail fada is a' cumail cuimsigh chùimhne glè bheag.
- Air a phacadh ceithir sreathan cunntadairean gach bloc ochd-bhiota, le ceist is ùrachadh aon-turais a' laighe ann an aon loidhne chasan, agus a' sealltainn airraide bhiota leantainneach air an taobh a-muigh airson co-obraireachd le leathachadh vector.
- Bidh an filter an t-suid a' cur casg air iuchraichean a' nochdadh airson a' chiad uair, a' seachnain dàta sganadh aon-uair a bhith a' sallachadh am prìomh sketch, agus air a ghlanadh còmhla le leathachadh.
- Tha an feart `std` fosgailte gu dìreach gus seataichean stiùiridhean vector a lorg gu dinimigeach, agus às dèidh an fheart dìreach a dhùnadh, tillidh e slighe scalar glan is sàbhailte, gu tur co-chòrdail ri àrainneachd gun lìbhrig stannardach.
