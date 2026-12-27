## Performans Değerlendirmesi

Değerlendirme ortamı Apple M2 Max olup, `bench` yapılandırma dosyası (tam bağlantı etkinleştirildiğinde optimizasyon) kullanılarak gerçekleştirilmiştir. Tüm yollar, deterministik sonuçların parmak izi tutarlılığı ile doğrulanmıştır.

- `record_hash`: 8.24 ns/op, p99 9.58 ns, işlem kapasitesi 121.35 M op/s
- `estimate_hash`: 4.70 ns/op, p99 4.77 ns, işlem kapasitesi 212.62 M op/s
- `estimate_batch`: 2.47 ns/op, p99 2.60 ns, işlem kapasitesi 404.99 M op/s
- `decay_all` vektör yolu: 0.05 ns/yuva, işlem kapasitesi 19786.60 M op/s
- `decay_all` skaler yolu: 0.05 ns/yuva, işlem kapasitesi 20125.91 M op/s (derleyici otomatik olarak vektörleştirmiştir; her ikisi de birinci seviye önbellek bant genişliği ile sınırlıdır)
- Sabit bellek kullanımı: 34816 B
