## 성능 벤치마크

테스트 환경은 Apple M2 Max이며, `bench` 설정 파일(전체 링킹 최적화 활성화)로 실측했습니다. 모든 경로는 결정론적 결과 검증에서 지문 일치를 확인했습니다.

- `record_hash`: 8.24 ns/op, 처리량 121.40 M op/s
- `estimate_hash`: 4.75 ns/op, 처리량 210.72 M op/s
- `admit_hash`: 8.46 ns/op, 처리량 118.20 M op/s
- `estimate_batch`: 3.08 ns/op, 처리량 324.28 M op/s
- `reset` 벡터 경로: 3310.53 ns/op
- `reset` 스칼라 경로: 3366.95 ns/op(약 1.02배 향상, 주로 메모리 쓰기 대역폭에 제한됨)
- 고정 메모리 사용량: 196608 B
