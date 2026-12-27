# wsieve

Bibliothèque de cache compacte à double limite (nombre d'entrées et poids total) fondée sur l'algorithme d'éviction SIEVE (NSDI 2024), compatible `no_std` et `alloc`.

Un unique tableau de slots internalise clés, valeurs, poids, marqueurs d'accès et liens de file, indexés par `HashTable<u32>` de [hashbrown](https://crates.io/crates/hashbrown) et `IHasher` de [ihash](https://crates.io/crates/ihash). Chaque clé n'est stockée qu'une seule fois ; une réussite en lecture ne fait que positionner le drapeau `visited`, sans déplacer de nœud de liste chaînée. Le curseur d'éviction `hand` balaye de l'extrémité la plus ancienne vers la plus récente, accordant une seconde chance aux entrées déjà consultées.

## Évaluation des performances

Environnement d'évaluation : Apple M2 Max, profil `bench` (optimisation avec liaison complète), distribution de Zipf (espace de clés huit fois la capacité, deux cent mille opérations), comparée à un LRU à liste doublement chaînée reposant sur la même table de hachage sous-jacente.

- Capacité 4096, limite de poids 16384 :
  - `wsieve` : 11,84 ns/op (84,45 Mops/s), taux de défaut 23,39 %
  - LRU : 11,84 ns/op (84,44 Mops/s), taux de défaut 26,88 %
  - Ratio de temps : 1,00 ×, réduction
- Capacité 16384, poids maximal 65536 :
  - `wsieve` : 11,68 ns/op (85,62 Mops/s), taux d'échec 24,42 %
  - LRU : 12,36 ns/op (80,90 Mops/s), taux d'échec 25,40 %
  - Ratio d'accélération : 1,06, baisse du taux d'échec de 0,98 point de pourcentage

## Caractéristiques

- Maintient rigoureusement les doubles invariants `len() <= max_entry()` et `weight() <= max_weight()`
- La construction rejette les limites nulles et les plafonds d'entrées supérieurs à `u32::MAX` ; l'insertion ou la mise à jour rejette tout poids dépassant `max_weight`, sans altérer l'état existant du cache en cas d'échec
- Chemin d'atteinte sans réorganisation de liste chaînée ni allocation supplémentaire sur le tas ; requêtes par clé empruntée supportées
- Interface d'écriture par callback `insert_on_evict`, évitant l'allocation d'un `Vec` sur le chemin d'éviction à haute fréquence
- Entrées de poids nul prises en charge, toujours soumises à la limite d'entrées
- Réutilisation de la mémoire via une liste de slots libres ; `shrink_to_fit` récupère les slots vides en fin de tableau et compacte l'index
- Implémentation en Rust sûre, sans aucun bloc `unsafe`

## Démo d'utilisation

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // Marque page:1 comme visitée ; un second essai lui est réservé lors du balayage d'éviction.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // Après insertion de page:4, le poids total dépasse la limite (1200 > 1024) ; page:2, non visitée, est évacuée.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // Une insertion dépassant le poids maximal est refusée, sans modifier les entrées existantes.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## Description de l'interface

- `WSieve` : corps du cache
  - Construction et état : `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - Requêtes : `get`, `get_mut`, `peek`, `contains`, `iter`
  - Écriture et suppression : `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut` : résultat de retour de `insert`, contenant `replaced` et `evicted_li`
- `Iter` : itérateur parcourant les entrées résidentes du plus récent au plus ancien, sans modifier les marqueurs de visite
- `Error` : énumération d'erreurs (`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), implémente `Display` et `core::error::Error`
