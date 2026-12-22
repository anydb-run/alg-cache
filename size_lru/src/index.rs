//! Compact open-addressed hash index storing only entry slots.
//!
//! Keys live in the payload array; the index keeps a 32-bit hash and a 32-bit
//! entry position in one word. Linear probing with backward-shift deletion
//! keeps lookups allocation-free and removes tombstones.

use std::hash::{BuildHasher, Hash};

use ihash::IBuildHasher;

const EMPTY: u64 = u64::MAX;
const EMPTY_IDX: usize = u32::MAX as usize;
const INIT_CAP: usize = 8;
const LOAD_NUM: usize = 7;
const LOAD_DEN: usize = 10;

#[inline(always)]
fn try_pack(hash: u32, idx: usize) -> Option<u64> {
  // Reserve the high word of EMPTY for vacant slots.
  if idx >= EMPTY_IDX {
    return None;
  }
  Some(((idx as u64) << 32) | hash as u64)
}

#[inline(always)]
fn slot_hash(slot: u64) -> u32 {
  slot as u32
}

#[inline(always)]
fn slot_idx(slot: u64) -> usize {
  (slot >> 32) as usize
}

pub struct Index {
  slot_li: Vec<u64>,
  build: IBuildHasher,
  len: usize,
}

impl Default for Index {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

impl Index {
  #[inline]
  pub fn new() -> Self {
    Self {
      slot_li: Vec::new(),
      build: IBuildHasher::new(),
      len: 0,
    }
  }

  #[inline(always)]
  pub fn hash<Q: Hash + ?Sized>(&self, key: &Q) -> u32 {
    let h = self.build.hash_one(key);
    (h ^ (h >> 32)) as u32
  }

  #[inline]
  pub fn get(&self, hash: u32, eq: impl FnMut(usize) -> bool) -> Option<usize> {
    self.probe(hash, eq).map(|(_, idx)| idx)
  }

  #[inline]
  fn probe(&self, hash: u32, mut eq: impl FnMut(usize) -> bool) -> Option<(usize, usize)> {
    if self.len == 0 {
      return None;
    }
    let mask = self.slot_li.len() - 1;
    let mut pos = hash as usize & mask;
    loop {
      // SAFETY: slot_li.len() is a power of two and mask keeps pos in bounds.
      let slot = unsafe { *self.slot_li.get_unchecked(pos) };
      if slot == EMPTY {
        return None;
      }
      let idx = slot_idx(slot);
      if slot_hash(slot) == hash && eq(idx) {
        return Some((pos, idx));
      }
      pos = (pos + 1) & mask;
    }
  }

  #[inline]
  pub fn insert(&mut self, hash: u32, idx: usize) -> bool {
    let Some(packed) = try_pack(hash, idx) else {
      return false;
    };
    if self.slot_li.is_empty() {
      self.rehash(INIT_CAP);
    } else if self.len + 1 > self.slot_li.len() * LOAD_NUM / LOAD_DEN {
      self.rehash(self.slot_li.len() * 2);
    }
    let mask = self.slot_li.len() - 1;
    let mut pos = hash as usize & mask;
    // SAFETY: the load factor keeps at least one empty slot in the table.
    while unsafe { *self.slot_li.get_unchecked(pos) } != EMPTY {
      pos = (pos + 1) & mask;
    }
    unsafe {
      *self.slot_li.get_unchecked_mut(pos) = packed;
    }
    self.len += 1;
    true
  }

  #[inline]
  pub fn remove_idx(&mut self, hash: u32, idx: usize) -> bool {
    let Some((pos, _)) = self.probe(hash, |i| i == idx) else {
      return false;
    };
    self.shift_remove(pos);
    self.len -= 1;
    true
  }

  #[inline]
  pub fn replace_idx(&mut self, hash: u32, old_idx: usize, new_idx: usize) {
    if let (Some(packed), Some((pos, _))) =
      (try_pack(hash, new_idx), self.probe(hash, |i| i == old_idx))
    {
      self.slot_li[pos] = packed;
    }
  }

  fn rehash(&mut self, cap: usize) {
    debug_assert!(cap.is_power_of_two() && cap >= INIT_CAP);
    let mask = cap - 1;
    let mut next = vec![EMPTY; cap];
    for slot in self.slot_li.drain(..) {
      if slot == EMPTY {
        continue;
      }
      let mut pos = slot_hash(slot) as usize & mask;
      while next[pos] != EMPTY {
        pos = (pos + 1) & mask;
      }
      next[pos] = slot;
    }
    self.slot_li = next;
  }

  fn shift_remove(&mut self, mut hole: usize) {
    let mask = self.slot_li.len() - 1;
    let mut cur = (hole + 1) & mask;
    loop {
      // SAFETY: mask keeps cur inside slot_li.
      let slot = unsafe { *self.slot_li.get_unchecked(cur) };
      if slot == EMPTY {
        unsafe {
          *self.slot_li.get_unchecked_mut(hole) = EMPTY;
        }
        return;
      }
      let home = slot_hash(slot) as usize & mask;
      let dist_cur = cur.wrapping_sub(home) & mask;
      let dist_hole = hole.wrapping_sub(home) & mask;
      if dist_hole < dist_cur {
        unsafe {
          *self.slot_li.get_unchecked_mut(hole) = slot;
        }
        hole = cur;
      }
      cur = (cur + 1) & mask;
    }
  }
}
