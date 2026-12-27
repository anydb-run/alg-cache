## Performans Değerlendirmesi

Test ortamı Apple M2 Max'tır, `bench` yapılandırma dosyası (tam bağlama etkinleştirildiğinde optimizasyon) kullanılarak ölçülmüştür; tüm yollar deterministik sonuç doğrulama parmak iziyle tutarlılık sağlamıştır.

- `record_hash`: 8.24 ns/op, işlem hacmi 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, işlem hacmi 210.72 M op/s
- `admit_hash`: 8.46 ns/op, işlem hacmi 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, işlem hacmi 324.28 M op/s
- `reset` vektör yolu: 3310.53 ns/op
- `reset` skaler yol: 3366.95 ns/op (yaklaşık 1,02 kat iyileşme, ağırlıklı olarak bellek yazma bant genişliğiyle sınırlı)
- Sabit bellek kullanımı: 196608 B
