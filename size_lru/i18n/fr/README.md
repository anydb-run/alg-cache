# size_lru

Mettez en cache des objets de taille variable selon un budget en octets. LHD évince en priorité les entrées dont le nombre attendu de succès par octet est le plus faible, d'après les intervalles d'accès récents et l'historique des succès.

Un stockage d'objets peut l'utiliser pour mettre en cache des métadonnées ou des fragments chauds. La clé de cache doit inclure la version de l'objet et la position du fragment, afin d'éviter de lire d'anciennes données après une écriture par recouvrement.

## Utilisation

Le code complet et exécutable est disponible dans [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs).

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // La valeur sur le point d'être retirée peut être lue avant l'éviction
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("Éviction key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // Puis écrivez une nouvelle entrée pour déclencher l'éviction
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## Paramètres de taille

Le `size` de `set` représente le nombre d'octets occupés par la valeur elle-même. Le cache ajoute automatiquement à chaque enregistrement un surcoût fixe de `ENTRY_OVERHEAD` (96 octets), qui est comptabilisé dans le budget.

Un enregistrement, surcoût compris, qui dépasse le budget n'est pas écrit. Si la clé existe déjà, l'ancienne entrée est supprimée et le rappel est déclenché.

Le budget ne contraint que le total comptabilisé des entrées. L'espace réservé par le conteneur, les tables statistiques et les allocations de tas non déclarées affectent l'occupation réelle de la mémoire. Pour mettre en cache de gros objets, on peut facturer par fragment afin d'éviter de tronquer les longueurs dépassant la plage de `u32`.

## Rappels d'éviction

`OnRm` est déclenché avant une suppression ou une éviction, et permet de lire la valeur sur le point d'être retirée via `cache.peek(key)`. Le rappel ne reçoit qu'une référence en lecture seule au cache et ne peut pas modifier l'état du cache. Les écritures par recouvrement qui tiennent dans le budget ne déclenchent pas de rappel.

Lorsqu'aucun rappel n'est nécessaire, utilisez `Lhd::new(max)` ; le rappel par défaut `NoOnRm` n'effectue aucune action supplémentaire.

## Interface

- `Lhd::new(max)` : crée un cache avec le budget en octets spécifié.
- `Lhd::with_on_rm(max, on_rm)` : crée un cache avec un rappel de suppression.
- `get(&mut self, key)` : lit la valeur et met à jour les statistiques de succès.
- `peek(&self, key)` : lit la valeur sans mettre à jour les statistiques de succès.
- `set(&mut self, key, val, size)` : écrit ou met à jour une entrée, et évince si le budget est dépassé.
- `rm(&mut self, key)` : supprime selon la clé.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)` : consultent ou ajustent dynamiquement le budget en octets (lors d'une réduction de capacité, une éviction LHD est immédiatement effectuée et `OnRm` est déclenché), et indiquent le nombre d'entrées et si le cache est vide.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget` : échantillonnage de la mémoire libre multiplateforme (Linux combine cgroup v2 et `/proc/meminfo`, macOS lit `host_statistics64`) et contrôleur d'ajustement adaptatif avec bornes inférieure et supérieure, répartition égale par fragment et hystérésis anti-oscillation.
- `SizeLru` : interface de cache générique, implémentée par `Lhd` et `NoCache`.
- `NoCache` : cache à opérations nulles, utilisable dans du code générique pour désactiver le cache ou servir de référence.
- `ENTRY_OVERHEAD` : constante du surcoût fixe par enregistrement.

## Conception

- Séparation des métadonnées chaudes et des charges utiles froides. Lors de l'éviction par échantillonnage, seul le tableau de métadonnées, à 16 octets par entrée, est parcouru, ce qui réduit les défauts de ligne de cache.
- L'index regroupe un hachage 32 bits et un emplacement 32 bits dans un `u64`, et la clé n'est conservée que dans la charge utile, ce qui évite les clones redondants. Le sondage linéaire combiné à une suppression par déplacement vers l'arrière évite l'accumulation de tombes.
- La charge utile conserve le hachage de la clé, ce qui évite de parcourir à nouveau le chemin de l'objet lors de l'éviction et du déplacement des entrées en fin de tableau.
- Au démarrage à froid, une table de densité en lecture seule est partagée. Les tableaux de succès, d'évictions et de densité sont alloués à la demande pour chaque catégorie d'âge. La décroissance périodique ne traite que les catégories activées.
- Pour les petits caches, les candidats sont parcourus ; pour les grands, un échantillonnage aléatoire est effectué, avec au plus 256 entrées comparées. Le processus peut s'arrêter dès qu'une densité nulle est rencontrée. Lors de l'agrandissement d'une entrée existante, celle-ci est d'abord retirée de l'ensemble des candidats pour éviter qu'elle soit immédiatement évincée.

## Complexité

Lorsque la distribution des hachages est uniforme et la longueur des clés fixe, le temps attendu des requêtes et des suppressions est O(1). Une écriture qui évince e entrées a un temps amorti attendu de O(1 + e). Pour les clés longues, il faut aussi tenir compte du coût de hachage et de comparaison ; les rappels, la destruction et les mises à jour statistiques périodiques influencent également la latence d'une opération.

L'espace occupé par le tableau contigu et l'index est proportionnel au nombre maximal historique d'entrées, et la capacité est conservée après les suppressions. Chaque tableau statistique occupe 16 Kio ; lorsqu'ils sont tous activés, chaque instance totalise 672 Kio.

S'appuie sur [fastrand](https://crates.io/crates/fastrand) pour l'échantillonnage et [ihash](https://crates.io/crates/ihash) pour le calcul des hachages.

## Contexte

En 1966, László Bélády a proposé la stratégie d'éviction de cache optimale MIN/OPT : évincer l'entrée dont le prochain accès est le plus éloigné dans le futur. Cette stratégie exige de connaître à l'avance les requêtes futures et ne peut pas être implémentée directement.

En 2018, Nathan Beckmann et ses collègues ont publié dans NSDI [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann), modélisant l'éviction de cache comme un problème d'optimisation consistant à maximiser le nombre de succès sous une mémoire fixe : ils estiment le nombre attendu de succès à partir de l'historique des accès, le divisent par la taille de l'entrée pour obtenir la densité de succès, puis choisissent l'objet à évincer en conséquence.
