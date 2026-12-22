# s3fifo

Cache de memorie S3-FIFO, monofiat, cu protecție anti-scanare, facturată în funcție de ponderea în octeți.

Bazat pe structura cu trei cozi a S3-FIFO (coada small absoarbe scanările secvențiale unice, coada main păstrează elementele frecvent accesate, iar coada ghost înregistrează rezumatele elementelor evacuate din small pentru a permite promovarea directă la re-accesare), menține strict limita totală de octeți utilizați în timpul operațiilor de scriere și evacuare. Utilizează intern un singur indexare hash, o coadă dublu înlănțuită intruzivă și reutilizarea sloturilor, evitând clonarea cheilor și calculele hash repetate pe căile cu acces frecvent.

## Exemplu de utilizare

```rust
use s3fifo::S3Fifo;

fn main() {
  // Creează un cache cu o limită de 1000 de octeți (coada small are aproximativ 100 de octeți, coada main are aproximativ 900 de octeți).
  let mut cache = S3Fifo::new(1000);

  // Scrie elemente frecvent accesate și crește frecvența de acces prin get.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek doar citește valoarea, fără a crește frecvența de acces.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // O singură scanare secvențială umple coada small fără a evacua elementele frecvent accesate din main.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Redu bugetul în timpul rulării; porțiunea excedentară va fi imediat evacuată conform politicii.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Șterge activ elemente și golește cache-ul.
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

## Descrierea interfețelor

- `S3Fifo::new`: Creează o instanță de cache cu un buget maxim specificat în octeți (limita minimă este de 1 octet).
- `max_byte` și `used_byte`: Interoghează limita actuală a bugetului și numărul de octeți utilizați.
- `len` și `is_empty`: Interoghează numărul actual de elemente active și starea de golire.
- `set_max_byte`: Ajustează dinamic bugetul în octeți și evacuează imediat elementele care depășesc noua limită.
- `get` și `peek`: Citește valoarea din cache; `get` incrementează contorul de frecvență, în timp ce `peek` nu modifică starea de evacuare.
- `insert`: Scrie sau suprascrie un element cu o `weight_byte` explicită; dacă un singur element depășește limita, șterge cheia veche și returnează `false`.
- `remove` și `clear`: Elimină o cheie specificată și eliberează contorul de octeți sau golește toate elementele și înregistrările ghost.

## Dependențe

- [ihash](https://crates.io/crates/ihash)
