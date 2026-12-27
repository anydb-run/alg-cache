## Évaluation des performances

Environnement d'évaluation : Apple M2 Max. Mesures effectuées avec le profil `bench` (optimisation à l'activation du lien complet). Tous les chemins produisent des empreintes de résultats déterministes cohérentes.

- `record_hash` : 8.24 ns/op, débit 121.40 M op/s
- `estimate_hash` : 4.75 ns/op, débit 210.72 M op/s
- `admit_hash` : 8.46 ns/op, débit 118.20 M op/s
- `estimate_batch` : 3.08 ns/op, débit 324.28 M op/s
- `reset` chemin vectoriel : 3310.53 ns/op
- `reset` chemin scalaire : 3366.95 ns/op (amélioration d'environ 1,02×, principalement limitée par la bande passante d'écriture mémoire)
- Occupation mémoire constante : 196608 B
