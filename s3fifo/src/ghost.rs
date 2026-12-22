//! Bounded FIFO ghost history backed by an `ihash::HashMap` and circular ring.

use ihash::{Entry, HashMap, HashMapExt};

const GHOST_CAP: usize = 1024;
const GHOST_MASK: usize = GHOST_CAP - 1;

pub struct Ghost {
  map: HashMap<u64, u32>,
  ring: Vec<(u64, u32)>,
  head: usize,
  seq: u32,
}

impl Ghost {
  #[inline]
  pub fn new() -> Self {
    Self {
      map: HashMap::new(),
      ring: Vec::new(),
      head: 0,
      seq: 0,
    }
  }

  #[inline]
  pub fn take(&mut self, hash: u64) -> bool {
    if self.map.is_empty() {
      return false;
    }
    self.map.remove(&hash).is_some()
  }

  pub fn push(&mut self, hash: u64) {
    if self.ring.is_empty() && self.map.capacity() < GHOST_CAP {
      self.map.reserve(GHOST_CAP);
      self.ring.reserve_exact(GHOST_CAP);
    }
    let seq = match self.map.entry(hash) {
      Entry::Occupied(_) => return,
      Entry::Vacant(vacant) => {
        self.seq = self.seq.wrapping_add(1);
        let seq = self.seq;
        vacant.insert(seq);
        seq
      }
    };

    if self.ring.len() < GHOST_CAP {
      self.ring.push((hash, seq));
      return;
    }

    let (old_hash, old_seq) = self.ring[self.head];
    self.ring[self.head] = (hash, seq);
    self.head = (self.head + 1) & GHOST_MASK;
    if let Entry::Occupied(entry) = self.map.entry(old_hash)
      && *entry.get() == old_seq
    {
      entry.remove();
    }
  }

  #[inline]
  pub fn clear(&mut self) {
    self.map.clear();
    self.ring.clear();
    self.head = 0;
    self.seq = 0;
  }
}
