use size_lru::Index;

#[test]
fn collision_and_shift_delete() {
  let mut index = Index::new();
  // All hashes share home slot 0 in the initial table.
  for i in 0..5 {
    assert!(index.insert(0, i));
  }
  assert_eq!(index.get(0, |idx| idx == 3), Some(3));
  assert!(index.remove_idx(0, 2));
  assert_eq!(index.get(0, |idx| idx == 3), Some(3));
  assert_eq!(index.get(0, |idx| idx == 2), None);

  // Insert triggers growth; colliding entries remain reachable.
  assert!(index.insert(8, 99));
  assert_eq!(index.get(0, |idx| idx == 4), Some(4));
  assert_eq!(index.get(8, |idx| idx == 99), Some(99));

  index.replace_idx(0, 4, 40);
  assert_eq!(index.get(0, |idx| idx == 40), Some(40));
  assert_eq!(index.get(0, |idx| idx == 4), None);
}

#[test]
fn shift_delete_across_wrap() {
  let mut index = Index::new();
  // Hash 7 maps to the last slot of an 8-slot table; colliding entries wrap to 0 and 1.
  for i in 0..3 {
    assert!(index.insert(7, i));
  }
  assert!(index.remove_idx(7, 1));
  assert_eq!(index.get(7, |idx| idx == 0), Some(0));
  assert_eq!(index.get(7, |idx| idx == 2), Some(2));
  assert_eq!(index.get(7, |idx| idx == 1), None);
}

#[test]
fn empty_replace_is_noop() {
  let mut index = Index::new();
  index.replace_idx(0, 0, 1);
}

#[test]
fn grow_and_drain() {
  let mut index = Index::new();
  for i in 0..1000usize {
    assert!(index.insert((i as u32).wrapping_mul(2654435761), i));
  }
  for i in (0..1000).step_by(3) {
    let hash = (i as u32).wrapping_mul(2654435761);
    assert!(index.remove_idx(hash, i));
  }
  for i in 0..1000usize {
    let hash = (i as u32).wrapping_mul(2654435761);
    let found = index.get(hash, |idx| idx == i);
    assert_eq!(found, (i % 3 != 0).then_some(i));
  }
}

#[test]
fn overflow_idx_is_rejected_without_panic() {
  let mut index = Index::new();
  assert!(!index.insert(1, u32::MAX as usize));
  assert_eq!(index.get(1, |idx| idx == u32::MAX as usize), None);
}
