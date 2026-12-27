# heavy_keeper

Traceur de clés chaudes en mémoire résidente pour environnement `no_std`, implémentant l'algorithme de décroissance exponentielle HeavyKeeper.

Stockage des empreintes et des compteurs dans une table de buckets SoA de taille fixe, avec un tas min borné pour maintenir le Top-K ; écriture des clés froides sans allocation en tas.

Accélération de la décroissance par lots et de l'estimation par lots via [fearless_simd](https://crates.io/crates/fearless_simd) ; calcul de hachage avec [ihash](https://crates.io/crates/ihash).

${ ./bench.md }

## Fonctionnalités

- Occupation mémoire fixe : la table de buckets est stockée séparément en `fp_li` et `count_li` ; la capacité de la table et les emplacements Top-K sont déterminés à la création
- Décroissance exponentielle : calcul des probabilités de décroissance par table de recherche à virgule fixe en temps de compilation, source pseudo-aléatoire déterministe `xorshift64*` intégrée, aucune opération en virgule flottante à l'exécution
- Zéro allocation pour les clés froides : une copie des octets de la clé n'est allouée que lorsque la clé entre dans ou remplace une entrée du tas min borné
- Vectorisation portable : exécution de la décroissance par demi-vie par lots et de l'estimation de fréquence par lots via `fearless_simd` ; bascule automatique vers l'implémentation scalaire lorsque `std` est désactivé
- Zéro code unsafe : écrit en Rust entièrement sûr, les paramètres hors limites sont automatiquement bornés, aucune panique

## Démo d'utilisation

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

  // Affiche la capacité fixe de la table, le seuil du tas et la valeur estimée d'une clé unique
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // Estimation par lots d'un ensemble de hachages précalculés
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // Affiche les clés chaudes par ordre de compteur décroissant
  println!("top_li        : {:?}", tracker.top_li());

  // Applique une demi-vie globale et réinitialise pour réutilisation
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## Description de l'interface

- `HeavyKeeper::new(k, width, depth)` : crée un traceur avec une limite Top-K, une largeur de bucket et un nombre de lignes spécifiés ; largeur et lignes sont automatiquement bornés, la largeur est arrondie par excès à une puissance de deux
- `HeavyKeeper::with_k(k)` : crée un traceur avec la configuration résidente L1 par défaut
- `record(key)` : calcule le hachage et enregistre une occurrence de la clé, renvoie la fréquence estimée actuelle
- `record_with_hash(hash, key)` : enregistre une occurrence de la clé avec un hachage précalculé, n'accède au tas min que si la clé peut entrer dans le Top-K
- `record_hash(hash)` : met à jour uniquement les compteurs de la table de buckets, sans toucher au tas Top-K
- `estimate(key)` : renvoie la fréquence estimée actuelle de la clé
- `estimate_hash(hash)` : renvoie la fréquence estimée à partir d'un hachage précalculé
- `estimate_batch(hash_li, out)` : estimation vectorisée par lots des fréquences de hachage dans la plage du préfixe commun
- `decay_all()` : utilise `fearless_simd` pour effectuer un décalage global à droite (demi-vie) des compteurs de buckets et de Top-K, et supprime les entrées nulles
- `decay_all_scalar()` : implémentation scalaire de référence pour la demi-vie globale, destinée à la validation par comparaison
- `top_li()` : renvoie une tranche des clés chaudes et leurs compteurs, triés par fréquence estimée décroissante
- `min_top_count()` : renvoie le compteur minimal du tas min lorsqu'il est plein ; renvoie zéro s'il n'est pas plein ou si la limite est nulle
- `clear()` : vide la table de buckets, le Top-K et l'état de la source aléatoire
- `memory_bytes()` : renvoie la capacité en octets fixe de la table de buckets et des emplacements Top-K, sans inclure le contenu de longueur variable des clés chaudes conservées
