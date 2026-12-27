# tinylfu

고정 메모리의 TinyLFU 빈도 접근 필터로, 카운트-최소 스켈치·게이트키퍼 블룸 필터·주기적 절반 감쇠를 기반으로, 극히 낮은 메모리 오버헤드로 단일 스캔 트래픽을 차단하고 캐시 명중률을 높입니다.

표준 라이브러리 없는 환경에서 실행을 지원하며, 절반 감쇠와 제로화는 [fearless_simd](https://crates.io/crates/fearless_simd) 벡터 명령으로 가속되고, 원시 키 해시는 [ihash](https://crates.io/crates/ihash)로 제공되며, 전 과정에 불안전 코드가 없습니다.

${ ./bench.md }

## 사용 예시

```rust
use tinylfu::TinyLfu;

fn main() {
  // 약 1024개 활성 항목 기준으로 필터를 초기화합니다.
  let mut filter = TinyLfu::new(1024);

  // 열 키를 여러 번 기록하고, 냉 키를 한 번 기록합니다.
  for _ in 0..8 {
    filter.record_key(b"hot:profile");
  }
  filter.record_key(b"cold:scan");

  // 단일 항목의 빈도 추정치를 조회합니다.
  let hot_est = filter.estimate_key(b"hot:profile");
  let cold_est = filter.estimate_key(b"cold:scan");
  println!("hot={hot_est} cold={cold_est}");

  // 후보 빈도가 밀려난 항목보다 엄격히 높을 때만 접근을 허용합니다.
  println!(
    "admit hot over cold = {}",
    filter.admit_key(b"hot:profile", b"cold:scan")
  );
  println!(
    "admit cold over hot = {}",
    filter.admit_key(b"cold:scan", b"hot:profile")
  );

  // 사전 해싱된 키를 배치 기록 및 배치 조회합니다.
  let hash_li = [11u64, 22, 33, 44, 11, 11];
  filter.record_batch(&hash_li);
  let mut out = [0u8; 4];
  filter.estimate_batch(&hash_li[..4], &mut out);
  println!("batch={out:?}");

  // 벡터 명령으로 스켈치를 절반 감쇠하고 게이트키퍼 필터를 비웁니다.
  filter.reset();
  println!("hot after reset = {}", filter.estimate_key(b"hot:profile"));
  println!("cold after reset = {}", filter.estimate_key(b"cold:scan"));
  println!("memory_bytes = {}", filter.memory_bytes());
}
```

## 인터페이스 설명

- `TinyLfu::new`: 예상 열 키 규모에 따라 스켈치 폭, 게이트키퍼 비트 폭 및 절반 감쇠 임계값을 자동으로 유도합니다.
- `TinyLfu::with_params`: 스켈치 폭, 게이트키퍼 비트 폭 및 감쇠 임계값을 명시적으로 지정하며, 이의 거듭제곱으로 자동으로 반올림하고 영 또는 극소 매개변수를 안전하게 처리합니다. 게이트키퍼 비트 폭이 0이면 게이트키퍼 필터링을 건너뛰고, 임계값이 0이면 자동 절반 감쇠를 비활성화합니다.
- `record_hash`, `record_key`: 단일 액세스를 기록하고 포화 처리된 현재 빈도 추정치를 반환합니다.
- `record_batch`: 사전 해싱된 키를 배치로 기록하며, 감쇠 윈도우가 트리거되지 않는 구간에서는 교차 빠른 경로를 사용합니다.
- `estimate_hash`, `estimate_key`: 단일 항목의 현재 빈도 추정치를 조회합니다.
- `estimate_batch`: 교차 방식으로 두 슬라이스의 중복 접두사에 대한 빈도 추정치를 배치로 조회합니다.
- `admit_hash`, `admit_key`: 후보 빈도가 밀려난 항목보다 엄격히 높을 때 참을 반환합니다.
- `reset`: 벡터 명령으로 스켈치 카운터를 일괄 절반 감쇠하고, 게이트키퍼 필터를 제로화하며 샘플링 카운터를 절반으로 감쇠합니다.
- `clear`: 스켈치, 게이트키퍼 필터 및 샘플링 카운터를 제로화합니다.
- `memory_bytes`: 스켈치와 게이트키퍼 버퍼가 점유하는 힙 메모리 바이트 수를 반환합니다.

## 설계 포인트

- 빈도 카운팅은 4비트 포화 카운터를 사용하며, 상한을 15로 고정하여 핫 키의 장기간 독점을 방지하고 최소의 메모리 점유를 유지합니다.
- 각 8바이트 블록에 4개의 카운터 행을 패킹하여, 단일 조회와 업데이트가 동일한 캐시 라인 내에만 일어나도록 하고, 동시에 대외적으로 연속 바이트 배열을 노출하여 벡터 절반 감쇠와 연동합니다.
- 게이트키퍼 필터가 최초 등장하는 키를 차단하여 일회성 스캔 데이터가 메인 스켈치를 오염시키지 않도록 하며, 절반 감쇠 시 동기적으로 제로화합니다.
- 기본적으로 `std` 기능이 활성화되어 벡터 명령 집합을 동적으로 탐지하며, 기본 기능을 비활성화하면 순수 안전 스칼라 경로로 폴백하여 표준 라이브러리 없는 환경과 완전 호환됩니다.
