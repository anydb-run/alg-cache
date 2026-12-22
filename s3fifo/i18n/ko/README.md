# s3fifo

바이트 가중치 기반 과금 방식의 스캔 오염 방지 S3-FIFO 단일 스레드 메모리 캐시.

S3-FIFO의 3개 큐 구조(small 큐는 일회성 순차 스캔을 흡수하고, main 큐는 빈도가 높은 핫 항목을 유지하며, ghost 큐는 small 큐에서 퇴출된 항목의 요약 정보를 기록하여 재접근 시 바로 승급되도록 함)를 기반으로, 쓰기와 퇴출 시 총 바이트 점유량이 제한을 초과하지 않도록 엄격하게 유지합니다. 내부적으로는 단일 해시 인덱스, 침입형 양방향 큐 및 슬롯 재사용을 채택하여 핫 경로에서의 키 복제와 중복 해시 계산을 방지합니다.

## 사용 예시

```rust
use s3fifo::S3Fifo;

fn main() {
  // 최대 1000바이트 제한의 캐시를 생성합니다(small 큐 약 100바이트, main 큐 약 900바이트).
  let mut cache = S3Fifo::new(1000);

  // 핫 항목을 쓰고 get을 통해 접근 빈도를 높입니다.
  for key in 0_u32..4 {
    let _ = cache.insert(key, format!("hot-{key}"), 100);
    let _ = cache.get(&key);
  }

  // peek는 값만 읽으며 접근 빈도를 증가시키지 않습니다.
  let peeked = cache.peek(&0).map(String::as_str);
  println!("peek key 0: {peeked:?}, used_byte: {}", cache.used_byte());

  // 한 번의 순차 스캔으로 small 큐를 채워도 main에 있는 핫 항목은 퇴출되지 않습니다.
  for scan_key in 100_u32..140 {
    let _ = cache.insert(scan_key, format!("scan-{scan_key}"), 100);
  }
  println!(
    "after scan -> hot 0 present: {}, len: {}, used_byte: {}",
    cache.peek(&0).is_some(),
    cache.len(),
    cache.used_byte()
  );

  // 실행 중 예산을 축소하면 초과분은 즉시 정책에 따라 퇴출됩니다.
  cache.set_max_byte(400);
  println!(
    "after shrink to {} -> used_byte: {}, len: {}",
    cache.max_byte(),
    cache.used_byte(),
    cache.len()
  );

  // 항목을 수동으로 삭제하고 캐시를 비웁니다.
  let removed = cache.remove(&3);
  println!("removed key 3: {removed:?}");
  cache.clear();
  println!(
    "after clear -> empty: {}, used_byte: {}",
    cache.is_empty(),
    cache.used_byte()
  );
}
```

## 인터페이스 설명

- `S3Fifo::new`: 지정된 최대 바이트 예산으로 캐시 인스턴스를 생성합니다(최소 1바이트).
- `max_byte`와 `used_byte`: 현재 예산 상한과 사용 중인 바이트 수를 조회합니다.
- `len`과 `is_empty`: 현재 살아있는 항목 수와 비어 있는지 여부를 조회합니다.
- `set_max_byte`: 바이트 예산을 동적으로 조정하고 초과 항목을 즉시 퇴출합니다.
- `get`과 `peek`: 캐시 값을 읽습니다. `get`은 빈도 카운트를 증가시키고 `peek`는 퇴출 상태를 변경하지 않습니다.
- `insert`: 명시적인 `weight_byte`에 따라 항목을 쓰거나 덮어씁니다. 단일 항목이 제한을 초과하면 기존 키를 삭제하고 `false`를 반환합니다.
- `remove`와 `clear`: 지정된 키를 제거하고 바이트 카운트를 해제하거나, 모든 항목과 ghost 기록을 비웁니다.

## 의존성

- [ihash](https://crates.io/crates/ihash)
