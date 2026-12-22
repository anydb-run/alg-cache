# s3fifo

Cache mémoire monothread S3-FIFO anti-pollution par balayage, facturé au poids en octets.

Fondé sur la structure à trois files d'attente de S3-FIFO (la file `small` absorbe les balayages séquentiels ponctuels, la file `main` conserve les entrées chaudes à haute fréquence, et la file `ghost` enregistre les résumés des entrées expulsées de `small` pour permettre une promotion directe lors d'un nouvel accès), il maintient strictement l'occupation totale en octets sous la limite lors des écritures et des expulsions. En interne, il utilise un indexage par hachage unique, des files doublement chaînées intrusives et la réutilisation d'emplacements, évitant ainsi le clonage de clés et les calculs de hachage redondants sur les chemins critiques.

## Exemples d'utilisation

```rust
use s3fifo::S3Fifo;

fn main() {
  // Crée un cache avec une limite de 1000 octets (la file `small` occupe environ 100 octets, la file `main` environ 900 octets).
  let mut cache = S3Fifo::new(1000);

  // Écrit des entrées chaudes et augmente leur fréquence d'accès via `get`.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // `peek` se contente de lire la valeur sans augmenter la fréquence d'accès.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // Un balayage séquentiel unique remplit la file `small` sans expulser les entrées chaudes de la file `main`.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // Réduit le budget alloué en cours d'exécution ; les dépassements sont immédiatement expulsés selon la politique en vigueur.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // Supprime activement des entrées et vide le cache.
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

## Description des interfaces

- `S3Fifo::new` : Crée une instance de cache avec un budget maximal en octets spécifié (la limite minimale est de 1 octet).
- `max_byte` et `used_byte` : Permettent de consulter respectivement la limite actuelle du budget et le nombre d'octets déjà occupés.
- `len` et `is_empty` : Permettent de consulter respectivement le nombre d'entrées actives et l'état de vide du cache.
- `set_max_byte` : Ajuste dynamiquement le budget en octets et expulse immédiatement les entrées qui le dépassent.
- `get` et `peek` : Lisent la valeur du cache ; `get` incrémente le compteur de fréquence, tandis que `peek` ne modifie pas l'état d'expulsion.
- `insert` : Écrit ou remplace une entrée avec un `weight_byte` explicite ; si une seule entrée dépasse la limite, l'ancienne clé est supprimée et la fonction renvoie `false`.
- `remove` et `clear` : Suppriment une clé spécifiée et libèrent les octets correspondants, ou vident toutes les entrées ainsi que les enregistrements de la file `ghost`.

## Dépendances

- [ihash](https://crates.io/crates/ihash)
