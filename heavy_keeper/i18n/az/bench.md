## Performans qiymətləndirməsi

Qiymətləndirmə mühiti Apple M2 Max-dır, `bench` konfiqurasiya faylı ilə (tam linkləmə zamanı optimallaşdırma aktivləşdirilib) real sınaq aparılıb, bütün yollar deterministik nəticə yoxlamasından keçərək barmaq izi uyğundur.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, ötürmə qabiliyyəti 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, ötürmə qabiliyyəti 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, ötürmə qabiliyyəti 404.99 M op/s
- `decay_all` vektor yolu: 0.05 ns/slot, ötürmə qabiliyyəti 19786.60 M op/s
- `decay_all` skalyar yolu: 0.05 ns/slot, ötürmə qabiliyyəti 20125.91 M op/s (kompilyator avtomatik vektorlaşdırma aparır, hər ikisi birinci səviyyə keşin ötürmə qabiliyyəti ilə məhdudlaşır)
- Sabit yaddaş tutumu: 34816 B
