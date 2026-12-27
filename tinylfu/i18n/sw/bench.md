## Tathmini ya Utendaji

Mazingira ya tathmini ni Apple M2 Max, yaliyopimwa kwa kutumia faili ya usanidi `bench` (iliyoboreshwa wakati uunganishaji kamili unapowashwa); njia zote zimepitia uthibitishaji wa alama za matokeo ya uhakika zikiwa zinafanana.

- `record_hash`: 8.24 ns/op, upitishaji 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, upitishaji 210.72 M op/s
- `admit_hash`: 8.46 ns/op, upitishaji 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, upitishaji 324.28 M op/s
- Njia ya vekta ya `reset`: 3310.53 ns/op
- Njia ya skeli ya `reset`: 3366.95 ns/op (imarisho la takriban mara 1.02, kinachoathiriwa hasa na upitishaji wa uandikaji wa kumbukumbu)
- Matumizi ya kumbukumbu yasiyobadilika: 196608 B
