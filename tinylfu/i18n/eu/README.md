# tinylfu

Memoria konstanteko TinyLFU maiztasun-sartze-iragazkia, kontu-gutxien eskiza, atari Bloch iragazkia eta periodiko erdiezketa oinarritua; memoria kostu oso baxuarekin eskaneatze bakarreko trafikoak blokeatzen ditu, kache-erresuma hobetzeko.

Estandarrako liburutegirik gabeko inguruneetan exekutatzea onartzen du; erdiezketa-erorkuna eta zerotzea [fearless_simd](https://crates.io/crates/fearless_simd) bektore komandoek azeleratzen dituzte, gakoen hasheak [ihash](https://crates.io/crates/ihash) eskaintzen ditu, eta prozesu osoan segurtasunik gabeko kode zer da.

${ ./bench.md }

## Erabilera-erakusaldia

```rust
use tinylfu::TinyLfu;

fn main() {
  // Iragazkia inguruko 1024 aktibo-elementuengatik hasieratzen da.
  let mut filter = TinyLfu::new(1024);

  // Gako beroak maiz erregistratu; gako hotzak behin besterik.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Elementu bakar baten maiztasun-estimazioa kontsultatu.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Egoera-kandidatuaren maiztasunak baztertutako elementua zehazki gainditzen duenean sartzen da.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Aurrez hasheatu diren gakoak taldeka erregistratu eta taldeka kontsultatu.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Bektore komandoekin eskiza erdira murriztu eta atari-iragazkia garbitu.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Interfazearen azaldura

- `TinyLfu::new`: espero diren gako beroen tamenaren arabera eskizaren zabalera, atariaren bit-zabalera eta erdiezketa-hesia automatikoki ateratzen ditu.
- `TinyLfu::with_params`: eskizaren zabalera, atariaren bit-zabalera eta erorkun-ehesia espazituta zehazten ditu; bikoizketa honen gainetik gora biribiltzen du automatikoki eta balio zeroak edo parametro oso txikiak modu seguruan kudeatzen ditu; atariaren bit-zabalera zeroa denean atari-iragazketan salto egiten du, eta hesia zeroa denean erdiezketa automatikoa desaktibatzen da.
- `record_hash`, `record_key`: sarbide bakarra erregistratzen du eta saturazioa gero uneko maiztasun-estimazioa itzultzen du.
- `record_batch`: aurrez hasheatu diren gakoak taldeka erregistratzen ditu; erorkun-zerrendatik kanpiko tartean bide azkorrera interkalatuak erabiliz.
- `estimate_hash`, `estimate_key`: elementu baten uneko maiztasun-estimazioa kontsultatzen du.
- `estimate_batch`: bi zatiketa gainjartzen dituzten aurrezkiak interkalazio moduan taldeka kontsultatzen ditu maiztasun-estimazioak lortzeko.
- `admit_hash`, `admit_key`: egoera-kandidatuaren maiztasunak baztertutako elementua zehazki gainditzen duenean benedura itzultzen du.
- `reset`: bektore komandoek eskizaren zenbakatzaileak guztiz erdira murrizten ditu, atari-iragazkia zerotzen du eta lagin-kontatzailea erdira murrizten du.
- `clear`: eskiza, atari-iragazkia eta lagin-kontatzailea zerotzen ditu.
- `memory_bytes`: eskizak eta atariaren bufferrek gordailu-memorian erabiltzen dituzten byte kopurua itzultzen du.

## Diseinu-helburu nagusiak

- Maiztasun-kontaketa bit lau saturatutako zenbakatzaileak erabiltzen ditu, goierria hogei bost finkatua duela, puntu beroak mende luzeetan menperatzea eragoansteko eta memoria oso txikia erabiltzeko.
- Byte zortzi bloke bakoitzean lerro lau zenbakatzaile paketatuta daude; kontsulta bakarra eta eguneratzea kache-lerro berean geratzen dira, eta kanporantz byte jarraien matrizea ematen da bektore-erdiezketa egokitzeko.
- Atari-iragazkiak lehen aldaz agertzen diren gakoak blokeatzen ditu, eskaneatze bakarreko datuek eskiza nagusia kutsatzea eragoansteko; erdiezketa egiten denean zerotzen da.
- `std` ezaugarria modu lehenetsian gaituta bektore komando-tarteak dinamikan detektatzeko; ezaugarri lehenetsiak itzalean segurtasun-oso eskalar biderara berretzen da, estandarrako liburutegirik gabeko inguruneez guztiz konpatibila.
