//! # Fast non-cryptographic hashing
//!
//! Small multiply-rotate hasher (same idea as rustc's FxHasher).
//!
//! ## Usage
//!
//! Construct with `default()` or `with_capacity_and_hasher(n, Default::default())`; `new()` only
//! exists for the standard `RandomState`.
use std::{
    collections::{HashMap, HashSet},
    hash::{BuildHasherDefault, Hasher},
};

pub type FastHashMap<K, V> = HashMap<K, V, BuildHasherDefault<FastHasher>>;
pub type FastHashSet<T> = HashSet<T, BuildHasherDefault<FastHasher>>;

const MULTIPLIER: u64 = 0x517c_c1b7_2722_0a95;
const SEED: u64 = 0x243f_6a88_85a3_08d3;

#[derive(Clone, Copy, Debug)]
pub struct FastHasher(u64);

impl Default for FastHasher {
    #[inline]
    fn default() -> Self {
        Self(SEED)
    }
}

impl FastHasher {
    #[inline]
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(MULTIPLIER);
    }
}

impl Hasher for FastHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let (chunks, remainder) = bytes.as_chunks::<8>();
        for c in chunks {
            self.add(u64::from_le_bytes(*c));
        }
        if !remainder.is_empty() {
            let mut last = [0u8; 8];
            last[..remainder.len()].copy_from_slice(remainder);
            self.add(u64::from_le_bytes(last));
        }
    }

    // Integers are by far the most common key components; hash them with a single step instead of
    // going through the generic byte slice path. The signed variants forward to these.
    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.add(i as u64);
    }

    #[inline]
    fn write_u16(&mut self, i: u16) {
        self.add(i as u64);
    }

    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.add(i as u64);
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }

    #[inline]
    fn write_u128(&mut self, i: u128) {
        self.add(i as u64);
        self.add((i >> 64) as u64);
    }

    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }

    // The multiply leaves the best mixed bits at the top, while hash tables pick buckets from the
    // bottom, so rotate them down.
    #[inline]
    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, Hash};

    fn hash_of<T: Hash + ?Sized>(value: &T) -> u64 {
        BuildHasherDefault::<FastHasher>::default().hash_one(value)
    }

    #[test]
    fn equal_values_hash_equal() {
        assert_eq!(hash_of(&(3i32, -7i32)), hash_of(&(3i32, -7i32)));
        assert_eq!(hash_of(&(1u16, 2, 3)), hash_of(&(1u16, 2, 3)));
    }

    #[test]
    fn different_values_hash_differently() {
        assert_ne!(hash_of(&(1i32, 2i32)), hash_of(&(2i32, 1i32)));
        assert_ne!(hash_of(&[0u8; 3][..]), hash_of(&[0u8; 5][..]));
        assert_ne!(hash_of(&"ab"), hash_of(&"ba"));
        assert_ne!(hash_of(&0u64), hash_of(&(1u64 << 40)));
    }

    #[test]
    fn low_bits_are_well_distributed() {
        // Keys that only differ in their high bits must still spread over the low bits.
        let buckets: FastHashSet<u64> = (0..256u64).map(|i| hash_of(&(i << 32)) & 0xff).collect();
        assert!(
            buckets.len() > 128,
            "only {} distinct buckets",
            buckets.len()
        );
    }

    #[test]
    fn map_and_set_work() {
        let mut map = FastHashMap::default();
        map.insert([1u16; 16], 5u16);
        assert_eq!(map.get(&[1u16; 16]), Some(&5));
        let set: FastHashSet<_> = (0..1000).collect();
        assert_eq!(set.len(), 1000);
    }
}
