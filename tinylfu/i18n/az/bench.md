## Performans qiymətləndirməsi

Qiymətləndirmə mühiti Apple M2 Max olub, `bench` konfiqurasiya faylından (bütün linkləmə aktivləşdirildikdə optimallaşdırılmış) istifadə edilməklə real sınaq aparılmış, bütün yollar deterministik nəticə barmaq izinin uyğunluq yoxlamasından keçmişdir.

- `record_hash`: 8.24 ns/op, məhsuldarlıq 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, məhsuldarlıq 210.72 M op/s
- `admit_hash`: 8.46 ns/op, məhsuldarlıq 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, məhsuldarlıq 324.28 M op/s
- `reset` vektor yolu: 3310.53 ns/op
- `reset` skalyar yolu: 3366.95 ns/op (təxminən 1.02 dəfə artım; əsas məhdudlaşdırıcı amil yaddaşa yazma ötürmə qabiliyyətidir)
- Daimi yaddaş tutumu: 196608 B
