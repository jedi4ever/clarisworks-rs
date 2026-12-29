//! An in-memory least-recently-used cache bounded by the bytes its values hold.

use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;
use std::sync::Arc;

/// Values with a byte size; the oldest-used go first when the total passes the capacity.
pub struct ByteLru<K, V> {
    capacity: usize,
    used: usize,
    tick: u64,
    entries: HashMap<K, Entry<V>>,
    /// Last use -> key, oldest first.
    order: BTreeMap<u64, K>,
}

struct Entry<V> {
    value: Arc<V>,
    bytes: usize,
    used_at: u64,
}

impl<K: Eq + Hash + Clone, V> ByteLru<K, V> {
    /// An empty cache holding at most `capacity` bytes of values.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        ByteLru {
            capacity,
            used: 0,
            tick: 0,
            entries: HashMap::new(),
            order: BTreeMap::new(),
        }
    }

    /// The value for `key`, marked as just used.
    pub fn get(&mut self, key: &K) -> Option<Arc<V>> {
        self.tick += 1;
        let entry = self.entries.get_mut(key)?;
        self.order.remove(&entry.used_at);
        entry.used_at = self.tick;
        self.order.insert(self.tick, key.clone());
        Some(Arc::clone(&entry.value))
    }

    /// Stores `value` (of `bytes` bytes), evicting the least recently used values to make room.
    /// A value larger than the whole capacity is not kept.
    pub fn insert(&mut self, key: K, value: Arc<V>, bytes: usize) {
        self.remove(&key);
        if bytes > self.capacity {
            return;
        }
        while self.used + bytes > self.capacity {
            let Some((_, oldest)) = self.order.pop_first() else {
                break;
            };
            if let Some(entry) = self.entries.remove(&oldest) {
                self.used -= entry.bytes;
            }
        }
        self.tick += 1;
        self.used += bytes;
        self.order.insert(self.tick, key.clone());
        let used_at = self.tick;
        self.entries.insert(
            key,
            Entry {
                value,
                bytes,
                used_at,
            },
        );
    }

    fn remove(&mut self, key: &K) {
        if let Some(entry) = self.entries.remove(key) {
            self.order.remove(&entry.used_at);
            self.used -= entry.bytes;
        }
    }

    /// Bytes held now.
    #[cfg(test)]
    #[must_use]
    pub fn used_bytes(&self) -> usize {
        self.used
    }

    /// Number of values held.
    #[cfg(test)]
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_the_least_recently_used_by_bytes() {
        let mut cache = ByteLru::new(100);
        cache.insert("a", Arc::new(1), 40);
        cache.insert("b", Arc::new(2), 40);
        assert_eq!(cache.get(&"a").as_deref(), Some(&1));
        cache.insert("c", Arc::new(3), 40);
        assert!(cache.get(&"b").is_none(), "b was least recently used");
        assert_eq!(cache.get(&"a").as_deref(), Some(&1));
        assert_eq!(cache.get(&"c").as_deref(), Some(&3));
        assert_eq!(cache.used_bytes(), 80);
    }

    #[test]
    fn big_values_evict_several_and_too_big_are_skipped() {
        let mut cache = ByteLru::new(100);
        for (key, value) in [("a", 1), ("b", 2), ("c", 3)] {
            cache.insert(key, Arc::new(value), 30);
        }
        cache.insert("d", Arc::new(4), 70);
        assert_eq!(cache.len(), 2);
        assert!(cache.get(&"c").is_some());
        cache.insert("huge", Arc::new(5), 101);
        assert!(cache.get(&"huge").is_none());
        assert_eq!(cache.used_bytes(), 100);
    }

    #[test]
    fn replacing_a_key_frees_its_old_size() {
        let mut cache = ByteLru::new(100);
        cache.insert("a", Arc::new(1), 60);
        cache.insert("a", Arc::new(2), 50);
        assert_eq!(cache.used_bytes(), 50);
        assert_eq!(cache.get(&"a").as_deref(), Some(&2));
    }
}
