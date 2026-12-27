## Évaluation des performances

L'environnement d'évaluation est un Apple M2 Max ; les mesures réelles utilisent le fichier de configuration `bench` (optimisation active lors du lien complet). Tous les chemins ont été vérifiés par empreinte de résultats déterministes, garantissant leur cohérence.

- `record_hash` : 8,24 ns/op, p99 9,58 ns, débit 121,35 M op/s
- `estimate_hash` : 4,70 ns/op, p99 4,77 ns, débit 212,62 M op/s
- `estimate_batch` : 2,47 ns/op, p99 2,60 ns, débit 404,99 M op/s
- Chemin vectoriel `decay_all` : 0,05 ns/slot, débit 19786,60 M op/s
- Chemin scalaire `decay_all` : 0,05 ns/slot, débit 20125,91 M op/s (vectorisation automatique par le compilateur ; les deux chemins sont limités par la bande passante du cache de niveau 1)
- Occupation mémoire constante : 34816 B
