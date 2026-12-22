//! Open-addressed SWAR SwissTable index mapping `key -> slot_idx` (`u32`).
//!
//! Uses 8-byte parallel control-byte probing (`u64` SWAR) with `ihash::IBuildHasher`
//! and `DELETED` tombstone reuse, keeping lookups and evictions allocation-free.

use core::{
  hash::{BuildHasher, Hash},
  mem::replace,
};

use ihash::IBuildHasher;

const EMPTY: u8 = 0xFF;
const DELETED: u8 = 0x80;
const GROUP_LEN: usize = 8;
const INIT_CAP: usize = 16;
const HIGH_BITS: u64 = 0x8080_8080_8080_8080;
const LO_BITS: u64 = 0x0101_0101_0101_0101;

#[inline(always)]
const fn repeat_byte(b: u8) -> u64 {
  (b as u64).wrapping_mul(LO_BITS)
}

#[inline(always)]
const fn match_byte(word: u64, b: u8) -> u64 {
  let x = word ^ repeat_byte(b);
  x.wrapping_sub(LO_BITS) & !x & HIGH_BITS
}

#[inline(always)]
const fn h2(hash: u64) -> u8 {
  ((hash >> 57) as u8) & 0x7F
}

pub struct Index {
  ctrl: Vec<u8>,
  idx_li: Vec<u32>,
  build: IBuildHasher,
  len: usize,
  growth_left: usize,
}

impl Index {
  #[inline]
  pub fn new() -> Self {
    Self {
      ctrl: Vec::new(),
      idx_li: Vec::new(),
      build: IBuildHasher::new(),
      len: 0,
      growth_left: 0,
    }
  }

  #[inline(always)]
  pub fn hash_one<K: Hash>(&self, key: &K) -> u64 {
    self.build.hash_one(key)
  }

  #[inline]
  pub fn get(&self, hash: u64, eq: impl FnMut(u32) -> bool) -> Option<u32> {
    self.probe(hash, eq).map(|(_, idx)| idx)
  }

  #[inline]
  pub fn insert(&mut self, hash: u64, idx: u32, slot_hash: impl Fn(u32) -> u64) {
    if self.idx_li.is_empty() {
      self.rehash(INIT_CAP, slot_hash);
    } else if self.growth_left == 0 {
      let cap = self.idx_li.len();
      let next_cap = if self.len < (cap >> 1) { cap } else { cap * 2 };
      self.rehash(next_cap, slot_hash);
    }

    let cap = self.idx_li.len();
    let mask = cap - 1;
    let tag = h2(hash);
    let mut pos = (hash as usize) & mask;
    loop {
      let word = self.load_group(pos);
      let avail = word & HIGH_BITS;
      if avail != 0 {
        let slot = (pos + (avail.trailing_zeros() as usize >> 3)) & mask;
        // SAFETY: `slot < cap` and `ctrl.len() == cap + GROUP_LEN`.
        let was_empty = unsafe { *self.ctrl.get_unchecked(slot) } == EMPTY;
        self.set_ctrl(slot, tag);
        // SAFETY: `slot < cap == idx_li.len()`.
        unsafe {
          *self.idx_li.get_unchecked_mut(slot) = idx;
        }
        self.len += 1;
        if was_empty {
          self.growth_left -= 1;
        }
        return;
      }
      pos = (pos + GROUP_LEN) & mask;
    }
  }

  #[inline]
  pub fn remove_by_key(&mut self, hash: u64, eq: impl FnMut(u32) -> bool) -> Option<u32> {
    let (slot, idx) = self.probe(hash, eq)?;
    self.set_ctrl(slot, DELETED);
    self.len -= 1;
    Some(idx)
  }

  #[inline]
  pub fn remove_idx(&mut self, hash: u64, idx: u32) {
    if self.len == 0 {
      return;
    }
    let mask = self.idx_li.len() - 1;
    let tag = h2(hash);
    let mut pos = (hash as usize) & mask;
    loop {
      let word = self.load_group(pos);
      let mut m = match_byte(word, tag);
      while m != 0 {
        let slot = (pos + (m.trailing_zeros() as usize >> 3)) & mask;
        // SAFETY: `slot < idx_li.len()`.
        if unsafe { *self.idx_li.get_unchecked(slot) } == idx {
          self.set_ctrl(slot, DELETED);
          self.len -= 1;
          return;
        }
        m &= m - 1;
      }
      if match_byte(word, EMPTY) != 0 {
        return;
      }
      pos = (pos + GROUP_LEN) & mask;
    }
  }

  #[inline]
  pub fn clear(&mut self) {
    if !self.ctrl.is_empty() {
      self.ctrl.fill(EMPTY);
      let cap = self.idx_li.len();
      self.growth_left = (cap * 7) >> 3;
    }
    self.len = 0;
  }

  #[inline(always)]
  fn load_group(&self, pos: usize) -> u64 {
    // SAFETY: `pos < cap` and `ctrl.len() == cap + GROUP_LEN`, so 8 bytes from `pos` are valid.
    unsafe {
      let ptr = self.ctrl.as_ptr().add(pos).cast::<[u8; GROUP_LEN]>();
      u64::from_le_bytes(ptr.read_unaligned())
    }
  }

  #[inline(always)]
  fn set_ctrl(&mut self, slot: usize, val: u8) {
    let cap = self.idx_li.len();
    // SAFETY: `slot < cap` and `ctrl.len() == cap + GROUP_LEN`.
    unsafe {
      *self.ctrl.get_unchecked_mut(slot) = val;
      if slot < GROUP_LEN {
        *self.ctrl.get_unchecked_mut(cap + slot) = val;
      }
    }
  }

  #[inline]
  fn probe(&self, hash: u64, mut eq: impl FnMut(u32) -> bool) -> Option<(usize, u32)> {
    if self.len == 0 {
      return None;
    }
    let mask = self.idx_li.len() - 1;
    let tag = h2(hash);
    let mut pos = (hash as usize) & mask;
    loop {
      let word = self.load_group(pos);
      let mut m = match_byte(word, tag);
      while m != 0 {
        let slot = (pos + (m.trailing_zeros() as usize >> 3)) & mask;
        // SAFETY: `slot < idx_li.len()`.
        let idx = unsafe { *self.idx_li.get_unchecked(slot) };
        if eq(idx) {
          return Some((slot, idx));
        }
        m &= m - 1;
      }
      if match_byte(word, EMPTY) != 0 {
        return None;
      }
      pos = (pos + GROUP_LEN) & mask;
    }
  }

  #[cold]
  fn rehash(&mut self, cap: usize, slot_hash: impl Fn(u32) -> u64) {
    let old_ctrl = replace(&mut self.ctrl, vec![EMPTY; cap + GROUP_LEN]);
    let old_idx = replace(&mut self.idx_li, vec![0; cap]);
    let mask = cap - 1;
    let mut count = 0_usize;

    for (slot, &idx) in old_idx.iter().enumerate() {
      if (old_ctrl[slot] & 0x80) != 0 {
        continue;
      }
      let hash = slot_hash(idx);
      let tag = h2(hash);
      let mut pos = (hash as usize) & mask;
      loop {
        let word = self.load_group(pos);
        let avail = word & HIGH_BITS;
        if avail != 0 {
          let dst = (pos + (avail.trailing_zeros() as usize >> 3)) & mask;
          self.set_ctrl(dst, tag);
          // SAFETY: `dst < cap == idx_li.len()`.
          unsafe {
            *self.idx_li.get_unchecked_mut(dst) = idx;
          }
          break;
        }
        pos = (pos + GROUP_LEN) & mask;
      }
      count += 1;
    }
    self.len = count;
    self.growth_left = ((cap * 7) >> 3) - count;
  }
}
