# heavy_keeper

`no_std` 환경을 위한 상주 메모리 핫키 추적기로, HeavyKeeper 지수 감쇠 알고리즘을 구현합니다.

고정 크기의 SoA 버킷 테이블로 지문과 카운트를 저장하고, 경계 있는 최소 힙을 통해 Top-K를 유지하며, 콜드키 작성 시 힙 할당이 없습니다.

[fearless_simd](https://crates.io/crates/fearless_simd)를 통한 배치 감쇠 및 배치 추정 가속을 지원하며, 해시 계산에는 [ihash](https://crates.io/crates/ihash)를 사용합니다.

${ ./bench.md }

## 기능

- 고정 메모리 사용량: 버킷 테이블은 `fp_li`와 `count_li`로 분리 저장되며, 테이블 용량과 Top-K 슬롯은 생성 시 확정
- 지수 감쇠: 컴파일 시 고정 소수점 테이블 조회로 감쇠 확률을 계산하고, 내장된 결정론적 `xorshift64*` 의사 난수 소스를 사용하며, 런타임에 부동 소수점 연산 없음
- 콜드키 제로 할당: 키가 경계 있는 최소 힙에 진입하거나 교체될 때만 키 바이트 복사본을 할당
- 이식 가능한 벡터화: `fearless_simd`를 통해 배치 반감 감쇠 및 배치 빈도 추정을 실행하고, `std`가 비활성화되면 자동으로 스칼라 구현으로 회귀
- 제로 안전하지 않은 코드: 순수 안전 Rust로 작성, 예외 경계 매개변수 자동 클램핑, 패닉 유발 없음

## 사용 예시

```rust
use heavy_keeper::HeavyKeeper;

fn main() {
  let mut tracker = HeavyKeeper::with_k(3);

  for _ in 0..50 {
    tracker.record(b"hot:home");
  }
  for _ in 0..30 {
    tracker.record(b"hot:search");
  }
  for _ in 0..15 {
    tracker.record(b"hot:profile");
  }
  for i in 0..200u32 {
    let key = format!("cold:{i}");
    tracker.record(key.as_bytes());
  }

  // 고정 테이블 용량, 힙 임계값 및 단일 키 추정값 출력
  println!("memory_bytes  : {}", tracker.memory_bytes());
  println!("min_top_count : {}", tracker.min_top_count());
  println!("est(hot:home) : {}", tracker.estimate(b"hot:home"));

  // 미리 계산된 해시 그룹을 배치로 추정
  let hash_li = [
    ihash::hash64(b"hot:home"),
    ihash::hash64(b"hot:search"),
    ihash::hash64(b"cold:0"),
  ];
  let mut out_li = [0u32; 3];
  tracker.estimate_batch(&hash_li, &mut out_li);
  println!("batch_est     : {out_li:?}");

  // 카운트 값 내림차순으로 핫키 출력
  println!("top_li        : {:?}", tracker.top_li());

  // 전체 반감 후 비우고 재사용
  tracker.decay_all();
  println!("after_decay   : {:?}", tracker.top_li());

  tracker.clear();
  println!("after_clear   : {:?}", tracker.top_li());
}
```

## 인터페이스 설명

- `HeavyKeeper::new(k, width, depth)`: 지정된 Top-K 상한, 버킷 너비 및 행 수를 가진 추적기를 생성; 너비와 행 수는 자동으로 클램핑되며, 너비는 2의 거듭제곱으로 올림 처리
- `HeavyKeeper::with_k(k)`: 기본 L1 상주 구성을 사용하여 추적기를 생성
- `record(key)`: 해시를 계산하고 키 발생을 한 번 기록하며, 현재 추정 빈도를 반환
- `record_with_hash(hash, key)`: 미리 계산된 해시로 키 발생을 기록하며, Top-K에 진입할 가능성이 있을 때만 최소 힙에 접근
- `record_hash(hash)`: 버킷 테이블 카운트만 업데이트하고 Top-K 힙에는 영향을 주지 않음
- `estimate(key)`: 키의 현재 추정 빈도를 반환
- `estimate_hash(hash)`: 미리 계산된 해시에 따라 추정 빈도를 반환
- `estimate_batch(hash_li, out)`: 벡터화된 배치로 공통 접두사 범위 내 해시 빈도를 추정
- `decay_all()`: `fearless_simd`를 사용하여 버킷 카운트와 Top-K 카운트를 전체적으로 우측 시프트하여 절반으로 줄이고, 0이 된 항목을 제거
- `decay_all_scalar()`: 스칼라 참조 구현의 전체 반감 기능으로, 대조 검증에 사용
- `top_li()`: 추정 빈도 내림차순으로 정렬된 핫키 슬라이스와 카운트를 반환
- `min_top_count()`: 최소 힙이 가득 찼을 때의 최소 카운트를 반환하며, 가득 차지 않았거나 상한이 0이면 0을 반환
- `clear()`: 버킷 테이블, Top-K 및 난수 소스 상태를 초기화
- `memory_bytes()`: 버킷 테이블과 Top-K 슬롯의 고정 바이트 용량을 반환하며, 이미 할당된 핫키의 가변 길이 바이트 내용 미포함
