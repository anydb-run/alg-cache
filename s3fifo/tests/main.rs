use core::sync::atomic::{AtomicUsize, Ordering};
use std::rc::Rc;

use aok::{OK, Void};
use ihash::{HashMap, HashMapExt};
use s3fifo::S3Fifo;

#[ctor::ctor(unsafe)]
fn _log_init() {
  log_init::init();
}

#[test]
fn sequential_scan_does_not_evict_hot_entries() -> Void {
  // 1000-byte budget => ~100-byte small queue, ~900-byte main queue.
  let mut cache = S3Fifo::new(1000);
  for i in 0_u32..5 {
    assert!(cache.insert(i, vec![i as u8; 50], 50));
    // Touch twice so hot entries promote to main with remaining frequency.
    assert!(cache.get(&i).is_some());
    assert!(cache.get(&i).is_some());
  }

  // Trigger promotion to main queue by filling small queue slightly.
  for i in 100_u32..110 {
    assert!(cache.insert(i, vec![0_u8; 50], 50));
  }
  // Keep hot entries warm before giant sequential scan.
  for i in 0_u32..5 {
    assert!(cache.get(&i).is_some());
    assert!(cache.get(&i).is_some());
  }

  // 10x capacity one-hit sequential scan.
  for i in 1000_u32..1200 {
    assert!(cache.insert(i, vec![9_u8; 50], 50));
    assert!(cache.used_byte() <= cache.max_byte());
  }

  for i in 0_u32..5 {
    assert_eq!(
      cache.peek(&i).map(Vec::len),
      Some(50),
      "hot key {i} evicted"
    );
  }
  OK
}

#[test]
fn ghost_queue_promotes_reinserted_small_eviction() -> Void {
  // 1000-byte budget => small_max = 100, main ~ 900.
  let mut cache = S3Fifo::new(1000);

  // Fill main queue with hot entries totaling 800 bytes.
  for i in 0_u32..8 {
    assert!(cache.insert(i, i, 100));
    assert!(cache.get(&i).is_some());
  }

  // Insert cold target key (500) and overflow capacity so 0..8 promote to main and 500 is evicted from small.
  assert!(cache.insert(500, 500, 100));
  assert!(cache.insert(501, 501, 100));
  assert!(cache.insert(502, 502, 100));
  assert!(cache.peek(&500).is_none());

  // Re-inserting 500 hits ghost and promotes directly into main queue.
  assert!(cache.insert(500, 500, 100));
  // Flood small queue with fresh one-hit entries; 500 in main survives small churn.
  for i in 600_u32..608 {
    assert!(cache.insert(i, i, 100));
  }
  assert_eq!(cache.peek(&500), Some(&500));
  OK
}

#[test]
fn peek_does_not_bump_frequency() -> Void {
  let mut cache = S3Fifo::new(300);
  // small_max = 30. Insert key 1 (weight 100) and only peek it.
  assert!(cache.insert(1_u32, 10_u32, 100));
  assert_eq!(cache.peek(&1), Some(&10));
  assert_eq!(cache.peek(&1), Some(&10));

  // Insert keys 2..=4 (each weight 100) to push key 1 out of small without promotion.
  assert!(cache.insert(2, 20, 100));
  assert!(cache.insert(3, 30, 100));
  assert!(cache.insert(4, 40, 100));
  assert_eq!(cache.peek(&1), None);
  OK
}

#[test]
fn byte_budget_shrink_update_remove_and_clear() -> Void {
  let mut cache = S3Fifo::new(300);
  assert!(!cache.insert(99_u32, vec![0_u8; 400], 400));
  assert_eq!(cache.used_byte(), 0);
  assert!(cache.is_empty());

  assert!(cache.insert(1, vec![1_u8; 100], 100));
  assert!(cache.insert(2, vec![2_u8; 100], 100));
  assert!(cache.insert(3, vec![3_u8; 100], 100));
  assert_eq!(cache.used_byte(), 300);
  assert_eq!(cache.len(), 3);

  // Overwrite key 2 with larger weight triggers eviction to stay <= 300.
  assert!(cache.insert(2, vec![7_u8; 120], 120));
  assert!(cache.used_byte() <= 300);

  // Overwrite key 2 with oversized payload removes old key 2 and returns false.
  assert!(!cache.insert(2, vec![8_u8; 400], 400));
  assert_eq!(cache.peek(&2), None);
  assert!(cache.used_byte() <= 300);

  // Shrink budget and verify immediate eviction.
  cache.set_max_byte(100);
  assert_eq!(cache.max_byte(), 100);
  assert!(cache.used_byte() <= 100);

  // Remove absent key returns None; removing existing releases bytes.
  assert_eq!(cache.remove(&999), None);
  if cache.peek(&3).is_some() {
    assert_eq!(cache.remove(&3).map(|v| v.len()), Some(100));
  }
  assert!(cache.used_byte() <= 100);

  cache.clear();
  assert_eq!(cache.used_byte(), 0);
  assert_eq!(cache.len(), 0);
  assert!(cache.is_empty());
  OK
}

#[test]
fn zero_weight_and_min_budget_edge_cases() -> Void {
  // Zero budget clamps to 1 byte.
  let mut cache = S3Fifo::new(0);
  assert_eq!(cache.max_byte(), 1);
  assert!(!cache.insert(1_u32, "too_big", 2));
  assert!(cache.insert(2, "fit_one", 1));
  assert_eq!(cache.used_byte(), 1);

  // Zero-weight entries fit even when byte budget is already full.
  for i in 10_u32..30 {
    assert!(cache.insert(i, "zero", 0));
  }
  assert_eq!(cache.used_byte(), 1);
  assert_eq!(cache.len(), 21);

  // Shrinking to 0 clamps to 1 and keeps valid state.
  cache.set_max_byte(0);
  assert_eq!(cache.max_byte(), 1);
  assert!(cache.used_byte() <= 1);

  // Remove zero-weight entry leaves byte budget intact.
  assert_eq!(cache.remove(&15), Some("zero"));
  assert_eq!(cache.len(), 20);
  assert_eq!(cache.used_byte(), 1);
  OK
}

#[test]
fn mixed_workload_maintains_exact_byte_accounting() -> Void {
  let mut cache = S3Fifo::new(4096);
  let mut state: u64 = 0x1234_5678_9ABC_DEF0;
  let mut mirror: HashMap<u32, (u32, usize)> = HashMap::new();

  for step in 0_u32..5000 {
    state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
    let key = (state >> 32) as u32 % 300;
    let op = (state >> 16) % 10;
    let weight = (((state >> 24) as usize) % 256).saturating_mul(2);

    match op {
      0..=4 => {
        let val = step;
        let ok = cache.insert(key, val, weight);
        assert_eq!(ok, weight <= cache.max_byte());
        if ok {
          mirror.insert(key, (val, weight));
        } else {
          mirror.remove(&key);
        }
      }
      5..=7 => {
        let got = cache.get(&key).copied();
        if let Some(v) = got {
          assert_eq!(mirror.get(&key).map(|entry| entry.0), Some(v));
        }
      }
      8 => {
        let removed = cache.remove(&key);
        let expected = mirror.remove(&key).map(|entry| entry.0);
        if removed.is_some() {
          assert_eq!(removed, expected);
        }
      }
      _ => {
        let new_max = if step % 2 == 0 { 2048 } else { 4096 };
        cache.set_max_byte(new_max);
      }
    }

    assert!(cache.used_byte() <= cache.max_byte());
    mirror.retain(|k, _| cache.peek(k).is_some());
    let expected_byte: usize = mirror.values().map(|entry| entry.1).sum();
    assert_eq!(cache.used_byte(), expected_byte);
    assert_eq!(cache.len(), mirror.len());
  }
  OK
}

struct DropSpy {
  id: u32,
  count: Rc<AtomicUsize>,
}

impl Drop for DropSpy {
  fn drop(&mut self) {
    let _ = self.id;
    self.count.fetch_add(1, Ordering::Relaxed);
  }
}

#[test]
fn drop_accounting_has_no_leaks_or_double_drops() -> Void {
  let dropped = Rc::new(AtomicUsize::new(0));
  let mut live_created = 0_usize;

  {
    let mut cache = S3Fifo::new(500);
    for i in 0_u32..40 {
      live_created += 1;
      let ok = cache.insert(
        format!("k-{i}"),
        DropSpy {
          id: i,
          count: Rc::clone(&dropped),
        },
        100,
      );
      assert!(ok);
    }
    // Overwrite an existing entry.
    live_created += 1;
    assert!(cache.insert(
      "k-39".to_owned(),
      DropSpy {
        id: 39,
        count: Rc::clone(&dropped),
      },
      100,
    ));
    // Oversized overwrite removes existing and drops the oversized value.
    live_created += 1;
    assert!(!cache.insert(
      "k-39".to_owned(),
      DropSpy {
        id: 39,
        count: Rc::clone(&dropped),
      },
      600,
    ));
    // Explicit remove returns ownership to caller, then drops at end of scope.
    let removed = cache.remove(&"k-38".to_owned());
    drop(removed);
    // Clear drops remaining live items without double-dropping freed slots.
    cache.clear();
    assert_eq!(dropped.load(Ordering::Relaxed), live_created);

    live_created += 1;
    assert!(cache.insert(
      "final".to_owned(),
      DropSpy {
        id: 99,
        count: Rc::clone(&dropped),
      },
      50,
    ));
  }

  assert_eq!(dropped.load(Ordering::Relaxed), live_created);
  OK
}

#[test]
fn usize_max_budget_evicts_without_overflow() -> Void {
  let mut cache = S3Fifo::new(usize::MAX);
  assert!(cache.insert(1_u32, "full", usize::MAX));
  assert_eq!(cache.used_byte(), usize::MAX);

  // Inserting weight 1 must evict key 1 rather than saturating to no-op and overflowing.
  assert!(cache.insert(2_u32, "one", 1));
  assert_eq!(cache.peek(&1), None);
  assert_eq!(cache.peek(&2), Some(&"one"));
  assert_eq!(cache.used_byte(), 1);
  assert_eq!(cache.len(), 1);

  // Overwriting an existing entry to push total past usize::MAX must evict the other entry.
  cache.clear();
  assert!(cache.insert(1_u32, "big", usize::MAX - 5));
  assert!(cache.insert(2_u32, "small", 5));
  assert_eq!(cache.used_byte(), usize::MAX);
  assert!(cache.insert(2_u32, "bigger", 10));
  assert_eq!(cache.peek(&1), None);
  assert_eq!(cache.peek(&2), Some(&"bigger"));
  assert_eq!(cache.used_byte(), 10);

  // Increasing an existing entry from usize::MAX - 10 to usize::MAX evicts a 10-byte peer.
  cache.clear();
  assert!(cache.insert(1_u32, "almost", usize::MAX - 10));
  assert!(cache.insert(2_u32, "peer", 10));
  assert_eq!(cache.used_byte(), usize::MAX);
  assert!(cache.insert(1_u32, "full_now", usize::MAX));
  assert_eq!(cache.peek(&2), None);
  assert_eq!(cache.peek(&1), Some(&"full_now"));
  assert_eq!(cache.used_byte(), usize::MAX);

  // Zero-weight entries coexist at usize::MAX and survive shrink cleanly.
  cache.clear();
  assert!(cache.insert(2_u32, "ten", 10));
  assert!(cache.insert(3_u32, "zero", 0));
  assert!(cache.insert(4_u32, "cap", usize::MAX - 10));
  assert_eq!(cache.used_byte(), usize::MAX);
  cache.set_max_byte(100);
  assert!(cache.used_byte() <= 100);
  OK
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct SameHashKey(u32);

impl core::hash::Hash for SameHashKey {
  fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
    0xDEAD_BEEF_u64.hash(state);
  }
}

#[test]
fn hash_collisions_disambiguate_get_remove_and_evict() -> Void {
  let mut cache = S3Fifo::new(256);
  for i in 0..8_u32 {
    assert!(cache.insert(SameHashKey(i), i * 10, 32));
  }
  assert_eq!(cache.len(), 8);
  for i in 0..8_u32 {
    assert_eq!(cache.get(&SameHashKey(i)), Some(&(i * 10)));
  }
  assert_eq!(cache.remove(&SameHashKey(3)), Some(30));
  assert_eq!(cache.peek(&SameHashKey(3)), None);
  assert_eq!(cache.peek(&SameHashKey(4)), Some(&40));

  // Force eviction among remaining colliding keys; surviving entries stay intact.
  assert!(cache.insert(SameHashKey(99), 990, 128));
  assert!(cache.used_byte() <= 256);
  assert_eq!(cache.peek(&SameHashKey(99)), Some(&990));
  OK
}
