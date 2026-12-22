# size_lru

바이트 예산에 따라 가변 길이 객체를 캐싱합니다. LHD는 최근 액세스 간격과 과거 히트 현황을 기반으로 바이트당 예상 히트 횟수가 낮은 항목을 우선 제거합니다.

객체 스토리지에서 이를 사용하여 메타데이터나 핫 스키스를 캐싱할 수 있습니다. 캐시 키에는 객체 버전과 스키스 위치를 포함하여 덮어쓰기 후 구버전 콘텐츠를 읽는 것을 방지해야 합니다.

## 사용

전체 실행 가능 코드는 [basic.rs](https://atomgit.com/anydb/alg-cache/blob/main/size_lru/examples/basic.rs)에서 확인할 수 있습니다.

```rust
use size_lru::{ENTRY_OVERHEAD, Lhd, OnRm};

struct EvictLogger;

impl OnRm<String, Lhd<String, String, EvictLogger>> for EvictLogger {
  // 제거 전에 곧 삭제될 값을 읽을 수 있습니다
  fn call(&mut self, key: &String, cache: &Lhd<String, String, EvictLogger>) {
    if let Some(val) = cache.peek(key) {
      println!("제거 key={key} val={val}");
    }
  }
}

fn main() {
  let payload = 20;
  let max = 2 * (payload + ENTRY_OVERHEAD as usize);
  let mut cache: Lhd<String, String, EvictLogger> =
    Lhd::with_on_rm(max, EvictLogger);

  let a = "a".repeat(payload);
  let b = "b".repeat(payload);
  cache.set("a".into(), a, payload as u32);
  cache.set("b".into(), b, payload as u32);

  assert_eq!(cache.get("a"), Some(&"a".repeat(payload)));
  assert_eq!(cache.get("b"), Some(&"b".repeat(payload)));

  // 한 항목을 더 저장하여 제거를 트리거합니다
  cache.set("c".into(), "c".repeat(payload), payload as u32);
  assert_eq!(cache.len(), 2);
  assert!(cache.size() <= max);
}
```

```bash
cargo run -p size_lru --example basic
```

## 크기 매개변수

`set`의 `size`는 값 자체가 차지하는 바이트 수를 나타냅니다. 캐시는 각 레코드에 `ENTRY_OVERHEAD`(96바이트) 고정 오버헤드를 자동으로 추가하여 예산에 포함합니다.

단일 레코드가 오버헤드 포함 예산을 초과하면 저장되지 않습니다. 해당 키가 이미 존재하는 경우 이전 항목을 제거하고 콜백을 트리거합니다.

예산은 항목의 계상 총액만 제한합니다. 컨테이너 예약 공간, 통계 테이블, 미보고 힙 할당은 실제 메모리 사용량에 영향을 미칩니다. 큰 객체를 캐시할 경우 슬라이스별로 비용 계산하여 `u32` 범위를 초과하는 길이가 잘리는 것을 방지할 수 있습니다.

## 제거 콜백

`OnRm`은 삭제 또는 제거 전에 트리거되며, `cache.peek(key)`를 통해 곧 제거될 값을 읽을 수 있습니다. 콜백은 읽기 전용 캐시 참조만 제공하므로 캐시 상태를 수정할 수 없습니다. 수용 가능한 덮어쓰기는 콜백을 트리거하지 않습니다.

콜백이 필요 없는 경우 `Lhd::new(max)`를 사용하며, 기본 콜백인 `NoOnRm`은 추가 작업을 수행하지 않습니다.

## 인터페이스

- `Lhd::new(max)`: 지정된 바이트 예산의 캐시를 생성합니다.
- `Lhd::with_on_rm(max, on_rm)`: 삭제 콜백이 있는 캐시를 생성합니다.
- `get(&mut self, key)`: 값을 읽고 히트 통계를 업데이트합니다.
- `peek(&self, key)`: 값을 읽되 히트 통계를 갱신하지 않습니다.
- `set(&mut self, key, val, size)`: 항목을 작성하거나 갱신하며, 예산 초과 시 제거합니다.
- `rm(&mut self, key)`: 키 기준으로 삭제합니다.
- `size(&self)`, `max(&self)`, `set_max(&mut self, max)`, `len(&self)`, `is_empty(&self)`: 바이트 예산을 확인하거나 동적으로 조정합니다(수축 시 즉시 LHD에 따라 제거하고 `OnRm`을 트리거). 항목 수 및 비어 있는지 여부도 확인할 수 있습니다.
- `MemProbe`, `SysMemProbe`, `AdaptiveCfg`, `AdaptiveBudget`: 크로스플랫폼 유휴 메모리 샘플링(Linux는 cgroup v2와 `/proc/meminfo`를 종합하고, macOS는 `host_statistics64`를 읽음) 및 상하한 클램핑, 슬라이스 균등 분배, 헤이스테시스 디바운싱을 갖춘 적응형 용량 조정 컨트롤러.
- `SizeLru`: 범용 캐시 인터페이스로, `Lhd`와 `NoCache` 모두 구현되어 있습니다.
- `NoCache`: noop 캐시로, 제네릭 코드에서 캐시를 비활성화하거나 베이스라인으로 사용할 수 있습니다.
- `ENTRY_OVERHEAD`: 각 레코드당 고정 오버헤드 상수.

## 설계

- 핫 메타데이터와 콜드 페이로드를 분리합니다. 샘플링 기반 제거 시 16바이트/항목의 메타데이터 배열만 스캔하여 캐시 라인 미스를 줄입니다.
- 인덱스는 32비트 해시와 32비트 슬롯을 하나의 `u64`에 패킹하고, 키는 페이로드에만 저장하여 중복 클론을 방지합니다. 선형 탐색과 후방 이동 삭제를 결합하여 무덤(톰브스톤) 축적을 피합니다.
- 페이로드는 키의 해시 값을 저장하여, 제거 및 말단 항목 이동 시 객체 경로를 다시 스캔할 필요가 없습니다.
- 콜드 스타트 시 읽기 전용 밀도 테이블을 공유합니다. 각 연령 카테고리는 필요에 따라 히트, 제거, 밀도 배열을 할당합니다. 주기적 감쇠는 활성화된 카테고리만 처리합니다.
- 작은 캐시는 후보를 순회하고, 큰 캐시는 무작위 샘플링으로 최대 256개 항목을 비교합니다. 밀도가 0인 항목에 도달하면 중단합니다. 기존 항목을 확장할 때는 먼저 후보 집합에서 제외하여 즉시 제거되는 것을 방지합니다.

## 복잡도

해시 분포가 균일하고 키 길이가 고정된 경우, 조회와 삭제의 기대 시간은 O(1)입니다. 한 번의 쓰기로 e개 항목이 제거될 때 기대 상각 시간은 O(1 + e)입니다. 긴 키의 경우 해시 및 비교 비용도 고려해야 하며, 콜백, 소멸, 주기적 통계 갱신도 단일 지연에 영향을 미칩니다.

연속 배열과 인덱스 사용량은 역대 최대 항목 수에 비례하며, 삭제 후에도 용량이 유지됩니다. 각 통계 배열은 16 KiB를 차지하며, 전부 활성화 시 인스턴스당 합계 672 KiB입니다.

샘플링에 [fastrand](https://crates.io/crates/fastrand), 해시 계산에 [ihash](https://crates.io/crates/ihash)를 사용합니다.

## 배경

1966년, László Bélády는 최적 캐시 제거 전략 MIN/OPT를 제안했습니다. 이 전략은 미래에 가장 늦게 접근될 항목을 제거하는 방식으로, 향후 요청을 예측해야 하므로 직접 구현할 수 없습니다.

2018년, Nathan Beckmann 등은 NSDI에서 [LHD: Improving Cache Hit Rate by Maximizing Hit Density](https://www.usenix.org/conference/nsdi18/presentation/beckmann)를 발표하여, 캐시 제거를 고정 메모리에서 히트 수를 최대화하는 최적화 문제로 모델링했습니다. 과거 접근 기록으로 기대 히트 수를 추정하고 항목 크기로 나누어 히트 밀도를 구한 뒤, 이를 기준으로 제거 대상을 선택합니다.
