# tinylfu

Filtru de admitere pe frecvență TinyLFU cu memorie constantă, bazat pe schiță minimă de numărători, filtru Bloom guardian și atenuare periodică prin înjumătățire, care interceptează traficul de scanare unică cu o suprasarcere de memorie extrem de redusă, îmbunătățind rata de incidență a cache-ului.

Suportă rularea în medii fără librăria standard; atenuarea prin înjumătățire și ștergerea la zero sunt accelerate prin instrucțiuni vectoriale [fearless_simd](https://crates.io/crates/fearless_simd), iar hash-ul cheilor brute este furnizat de [ihash](https://crates.io/crates/ihash), cu zero cod nesigur pe întreg parcursul.

${ ./bench.md }

## Demonstrare utilizare

```rust
use tinylfu::TinyLfu;

fn main() {
  // Inițializează filtrul pentru aproximativ 1024 de elemente active.
  let mut filter = TinyLfu::new(1024);

  // Înregistrează de mai multe ori cheile fierbinți și o singură dată cheile reci.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Interoghează estimarea frecvenței pentru un singur element.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // Admite numai dacă frecvența candidatului este strict superioară celei elementului eliminat.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Înregistrare în lot și interogare în lot a cheilor cu hash precalculat.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Înjumătățește schița prin instrucțiuni vectoriale și golește filtrul guardian.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Descrierea interfeței

- `TinyLfu::new`: derivă automat lățimea schiței, lățimea pe biți a guardianului și pragul de înjumătățire pe baza dimensiunii așteptate a cheilor fierbinți.
- `TinyLfu::with_params`: specifică explicit lățimea schiței, lățimea pe biți a guardianului și pragul de atenuare, rotunjind automat în sus la o putere a lui doi și tratând în mod sigur valorile nule sau parametrii extrem de mici; când lățimea pe biți a guardianului este zero, se omită filtrarea guardian, iar când pragul este zero, se dezactivează înjumătățirea automată.
- `record_hash`, `record_key`: înregistrează o accesare unică și returnează estimarea curentă a frecvenței după saturare.
- `record_batch`: înregistrare în lot a cheilor cu hash precalculat, folosind calea rapidă intercalată în intervalele care nu declanșează fereastra de atenuare.
- `estimate_hash`, `estimate_key`: interoghează estimarea curentă a frecvenței pentru un singur element.
- `estimate_batch`: interogare în lot, în mod intercalat, a estimărilor de frecvență pentru prefixele suprapuse ale a două slice-uri.
- `admit_hash`, `admit_key`: returnează adevărat dacă frecvența candidatului este strict superioară celei elementului eliminat.
- `reset`: înjumătățește uniform contorii schiței prin instrucțiuni vectoriale, pune la zero filtrul guardian și înjumătățește contorul de eșantionare.
- `clear`: pune la zero schița, filtrul guardian și contorul de eșantionare.
- `memory_bytes`: returnează numărul de octeți de memorie heap ocupați de zona de tampon a schiței și a guardianului

## Puncte de proiectare

- Numărarea frecvenței utilizează un contor saturat de patru biți, cu limita superioară fixată la cincisprezece, pentru a preveni monopolizarea pe termen lung de către cheile fierbinți și a menține o ocupare minimă a memoriei.
- În fiecare bloc de opt octeți se împachetează patru rânduri de contoare; o singură interogare și actualizare cad în aceeași linie de memorie cache, prezentând simultan un șir continuu de octeți pentru a facilita împărțirea pe jumătate a vectorului.
- Filtrul de poartă interceptează cheile apărute pentru prima oară, prevenind ca datele dintr-o scanare unică să contuzioneze schița principală, cu resetare sincronă la zero la împărțirea pe jumătate.
- Caracteristica `std` este activată implicit pentru detectarea dinamică a setului de instrucțiuni vectoriale; la dezactivarea caracteristicilor implicite, se revine la o rută scalară complet sigură, cu compatibilitate totală în medii fără bibliotecă standard.
