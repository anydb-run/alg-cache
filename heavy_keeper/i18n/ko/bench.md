## 성능 평가

평가 환경은 Apple M2 Max이며, `bench` 구성 파일(전체 링크 활성화 시 최적화)을 사용해 실측했으며, 모든 경로는 결정론적 결과 검증 지문 일치성을 통과했습니다.

- `record_hash`：8.24 ns/op，p99 9.58 ns，처리량 121.35 M op/s
- `estimate_hash`：4.70 ns/op，p99 4.77 ns，처리량 212.62 M op/s
- `estimate_batch`：2.47 ns/op，p99 2.60 ns，처리량 404.99 M op/s
- `decay_all` 벡터 경로：0.05 ns/slot，처리량 19786.60 M op/s
- `decay_all` 스칼라 경로：0.05 ns/slot，처리량 20125.91 M op/s（컴파일러 자동 벡터화, 두 경로 모두 1급 캐시 대역폭에 제한됨）
- 상수 메모리 사용량：34816 B
