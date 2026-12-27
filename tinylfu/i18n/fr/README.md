# tinylfu

Un filtre d'admission fréquentiste TinyLFU à empreinte mémoire constante, fondé sur un sketch de comptage minimal, un filtre de Bloom « gardien » et une décroissance périodique par division par deux, qui intercepte le trafic à balayage unique avec une surcharge mémoire minimale et améliore le taux de réussite du cache.

Compatible avec les environnements sans bibliothèque standard ; la décroissance par division par deux et la remise à zéro sont accélérées par les instructions vectorielles de [fearless_simd](https://crates.io/crates/fearless_simd), le hachage des clés brutes est assuré par [ihash](https://crates.io/crates/ihash), et l'ensemble du code est exempt de tout élément `unsafe`.

${ ./bench.md }

## Exemple d'utilisation

```rust
use tinylfu::TinyLfu;

fn main() {
  // Initialise le filtre pour environ 1024 éléments actifs.
  let mut filter = TinyLfu::new(1024);

  // Enregistre plusieurs fois des clés chaudes, une seule fois des clés froides.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // Interroge l'estimation de fréquence d'un élément.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // N'admet la candidate que si sa fréquence est strictement supérieure à celle de l'élément évincé.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // Enregistre et interroge en lot des clés pré-hachées.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // Divise le sketch par deux et réinitialise le filtre « gardien » au moyen d'instructions vectorielles.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## Description des interfaces

- `TinyLfu::new` : déduit automatiquement la largeur du sketch, la largeur en bits du « gardien » et le seuil de division par deux en fonction de la taille attendue des clés chaudes.
- `TinyLfu::with_params` : spécifie explicitement la largeur du sketch, la largeur en bits du « gardien » et le seuil de décroissance ; les valeurs sont automatiquement arrondies à la puissance de deux supérieure et traitées en toute sécurité en cas de zéro ou de paramètre très faible. Une largeur nulle pour le « gardien » passe outre le filtrage, un seuil nul désactive la division par deux automatique.
- `record_hash`, `record_key` : enregistrent une visite unique et renvoient l'estimation de fréquence actuelle après saturation.
- `record_batch` : enregistre en lot des clés pré-hachées et emprunte un chemin rapide entrelacé tant que la fenêtre de décroissance n'est pas déclenchée.
- `estimate_hash`, `estimate_key` : interrogent l'estimation de fréquence actuelle d'un élément.
- `estimate_batch` : interroge par entrelacement, en lot, les estimations de fréquence du préfixe commun à deux tranches.
- `admit_hash`, `admit_key` : renvoient `true` si la fréquence candidate est strictement supérieure à celle de l'élément évincé.
- `reset` : divise uniformément par deux les compteurs du sketch au moyen d'instructions vectorielles, remet à zéro le filtre « gardien » et divise par deux le compteur d'échantillonnage.
- `clear` : remet à zéro le sketch, le filtre « gardien » et le compteur d'échantillonnage.
- `memory_bytes` : renvoie le nombre d'octets de mémoire sur le tas occupés par le sketch et le buffer du « gardien ».

## Points clés de la conception

- Les compteurs de fréquence utilisent des compteurs saturants de quatre bits, plafonnés à quinze, afin d'empêcher que des clés très fréquentes ne monopolisent le système sur la durée tout en maintenant une empreinte mémoire minimale.
- Chaque bloc de huit octets regroupe quatre lignes de compteurs ; une même opération de lecture ou de mise à jour reste dans la même ligne de cache, tandis que les données sont exposées sous forme de tableau d'octets contigu pour faciliter la division par deux vectorielle.
- Le filtre « gardien » intercepte les clés rencontrées pour la première fois, empêchant que les données d'un balayage unique ne polluent le sketch principal ; il est remis à zéro simultanément lors de la division par deux.
- La fonctionnalité `std` est activée par défaut pour détecter dynamiquement les jeux d'instructions vectorielles ; sa désactivation déclenche un repli sur un chemin scalaire entièrement sûr, garantissant une compatibilité totale avec les environnements sans bibliothèque standard.
