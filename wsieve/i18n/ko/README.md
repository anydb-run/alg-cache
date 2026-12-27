# wsieve

SIEVE 대체 알고리즘(NSDI 2024) 기반의 컴팩트 이중 제한(항목 수 및 총 무게) 캐시 라이브러리로, `no_std` 및 `alloc` 지원.

내부적으로 단일 슬롯 배열에 키, 값, 무게, 접근 마커, 큐 링크를 저장하고, [hashbrown](https://crates.io/crates/hashbrown)의 `HashTable<u32>` 및 [ihash](https://crates.io/crates/ihash)의 `IHasher`로 슬롯을 인덱싱한다. 각 키는 단 한 번만 저장하며, 읽기 hit 시 `visited`만 설정하고 양방향 doubly-linked list 노드는 이동하지 않는다. 대체 커서 `hand`가 가장 오래된 쪽에서 가장 새로운 쪽으로 스캔하여 한 번 접근된 항목에 두 번째 기회를 부여한다.

## 성능 벤치마크

벤치마크 환경은 Apple M2 Max이며 `bench` 프로파일(전체 링크 시 최적화)을 사용한다. Zipf 분포(키 공간이 용량의 8배, 연산 수 20만) 조건에서 동일한 기반 해시 테이블을 사용하는 양방향 doubly-linked list LRU와 비교한다.

- 용량 4096, 무게 상한 16384:
  - `wsieve`: 11.84 ns/op (84.45 Mops/s), miss율 23.39%
  - LRU: 11.84 ns/op (84.44 Mops/s), miss율 26.88%
  - 처리 시간 비율: 1.00배, 미스율 3.49 포인트 감소
- 용량 16384, 무게 상한 65536:
  - `wsieve`: 11.68 ns/op (85.62 Mops/s), miss율 24.42%
  - LRU: 12.36 ns/op (80.90 Mops/s), miss율 25.40%
  - 가속비: 1.06배,

## 기능

- `len() <= max_entry()`와 `weight() <= max_weight()` 이중 불변량을 엄격하게 유지
- 생성 시 제로 제한 및 `u32::MAX` 초과 항목 상한 거부; `max_weight` 초과 가중치 쓰기/업데이트 거부, 실패 시 기존 캐시 상태 미변경
- 히트 경로 제로 링크드 리스트 재배열, 제로 추가 힙 할당; 빌려온 키 조회 지원
- 콜백 쓰기 인터페이스 `insert_on_evict` 제공, 빈번한 퇴출 경로에서 `Vec` 할당 방지
- 제로 가중치 항목 지원, 여전히 항목 상한 제약 적용
- 유휴 슬롯 링크 리스트로 메모리를 재사용하며, `shrink_to_fit`로 후방의 빈 슬롯을 회수하고 인덱스를 압축합니다
- 순수 안전 Rust 구현, `unsafe` 제로

## 사용 예시

```rust
use wsieve::{Error, WSieve};

fn main() -> Result<(), Error> {
  let mut cache = WSieve::try_new(4, 1024)?;

  cache.insert("page:1", "alpha", 300)?;
  cache.insert("page:2", "beta", 300)?;
  cache.insert("page:3", "gamma", 300)?;

  // page:1을 방문됨 상태로 표시하고, 대피 스캔 시 두 번째 기회를 부여합니다.
  assert_eq!(cache.get("page:1"), Some(&"alpha"));

  // page:4 삽입 후 총 가중치가 상한(1200 > 1024)을 초과하여, 미방문 page:2를 대피합니다.
  let out = cache.insert("page:4", "delta", 300)?;
  assert_eq!(out.evicted_li, vec![("page:2", "beta", 300)]);
  assert_eq!(cache.len(), 3);
  assert_eq!(cache.weight(), 900);

  // 가중치 상한을 초과하는 쓰기는 거부되며, 기존 항목은 변경되지 않습니다.
  assert_eq!(cache.insert("page:5", "huge", 2048), Err(Error::WeightExceedsMax));
  assert_eq!(cache.len(), 3);

  println!("len={} weight={}", cache.len(), cache.weight());
  for (key, val, weight) in cache.iter() {
    println!("{key} => {val} (weight={weight})");
  }
  Ok(())
}
```

## 인터페이스 설명

- `WSieve`: 캐시 본체
  - 생성 및 상태: `try_new`, `max_entry`, `max_weight`, `len`, `is_empty`, `weight`
  - 조회: `get`, `get_mut`, `peek`, `contains`, `iter`
  - 쓰기 및 삭제: `insert`, `insert_on_evict`, `remove`, `evict_one`, `trim_to_weight`, `trim_to_len`, `clear`, `shrink_to_fit`
- `InsertOut`: `insert`의 반환 결과로, `replaced`와 `evicted_li`를 포함합니다
- `Iter`: 최신에서 오래된 순서로 체류 항목을 순회하는 반복기로, 방문 마크를 변경하지 않습니다
- `Error`: 오류 열거형(`ZeroLimit`, `WeightExceedsMax`, `WeightOverflow`, `CapacityOverflow`), `Display`와 `core::error::Error` 구현
