# tinylfu

Filtre d'admissió de freqüència TinyLFU de memòria constant, basat en un esborrany de compte mínim, un filtre Bloom de guardià i un decaïment periòdic per meitat, que intercepeix el trànsit d'escaneig únic amb un cost de memòria mínim i millora la taxa d'encert de la memòria cau.

Compatible amb entorns sense biblioteca estàndard; el decaïment per meitat i el reinici a zero es remunten amb ordres vectorials de [fearless_simd](https://crates.io/crates/fearless_simd), i el hàixh de les claus originals el proporciona [ihash](https://crates.io/crates/ihash), sense cap codi no segur a tot el procés.

${ ./bench.md }

## Demonstració d'ús

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inicialitza el filtre per a uns 1024 elements actius.
  let mut filter = TinyLfu::new(1024);

  // Registra diverses vegades les claus calentes i una sola vegada la clau freda.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Consulta l'estimació de freqüència d'un element.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Admet el candidat només si la seva freqüència és estrictament superior a la de l'element eliminat.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Registra i consulta en lot claus pre-hàixxades.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Redueix l'esborrany per meitat mitjançant ordres vectorials i buida el filtre de guardià.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Descripció de la interfície

- `TinyLfu::new`: infereix automàticament l'amplada de l'esborrany, l'amplada en bits del guardià i el llindar de decaïment segons la mida prevista de claus calentes.
- `TinyLfu::with_params`: especifica explícitament l'amplada de l'esborrany, l'amplada en bits del guardià i el llindar de decaïment; es redoneja automàticament cap amunt fins a la potència de dos més propera i es tracten de forma segura els valors zero o molt petits; si l'amplada en bits del guardià és zero s'omés el filtratge de guardià, i si el llindar és zero es desactiva el decaïment automàtic.
- `record_hash`, `record_key`: registra un accés individual i retorna l'estimació de freqüència actual després de la saturació.
- `record_batch`: registra en lot claus pre-hàixxades; en intervals que no han activat la finestra de decaïment, segueix el camí ràpid entrellacat.
- `estimate_hash`, `estimate_key`: consulta l'estimació de freqüència actual d'un element.
- `estimate_batch`: consulta en lot, de forma entrellacada, les estimacions de freqüència del prefix superposat de dos tallers.
- `admit_hash`, `admit_key`: retorna cert quan la freqüència del candidat és estrictament superior a la de l'element eliminat.
- `reset`: redueix per meitat de forma uniforme tots els comptadors de l'esborrany mitjançant ordres vectorials, reinicia a zero el filtre de guardià i redueix per meitat el comptador de mostreig.
- `clear`: posa a zero l'esborrany, el filtre de guardià i el comptador de mostreig.
- `memory_bytes`: retorna el nombre de bytes de memòria apilada ocupats pels bufers de l'esborrany i del guardià.

## Punts de disseny

- El comptatge de freqüència utilitza comptadors saturats de quatre bits amb un límit fix de quinze, la qual cosa evita que les claus calentes monopolitzin el sistema durant llargs períodes i manté una ocupació de memòria mínima.
- Cada bloc de vuit bytes empaqueta quatre files de comptadors; una consulta o una actualització individual se situa dins la mateixa línia de memòria cau, i alhora es presenta un tauler de bytes contínu cap a l'exterior per afavorir el decaïment vectorial per meitat.
- El filtre de guardià intercepeix les claus que apareixen per primer cop, evitant que les dades d'un escaneig únic contaminin l'esborrany principal; quan es fa el decaïment per meitat, es reinicia a zero de manera simultània.
- Per defecte s'activa la funcionalitat `std` per detectar dinàmicament el conjunt d'ordres vectorials; en desactivar les funcionalitats per defecte, es recorre a un camí escalar totalment segur, amb compatibilitat completa amb entorns sense biblioteca estàndard.
