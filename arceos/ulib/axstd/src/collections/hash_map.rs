//! A `HashMap` backed by `hashbrown`, seeded from the system clock.

use core::hash::{BuildHasher, Hasher};
use core::ops::{Deref, DerefMut};

#[allow(deprecated)]
use core::hash::SipHasher;

/// Builds [`DefaultHasher`]s with a per-map random seed (like `std`'s `RandomState`).
#[derive(Clone, Debug)]
pub struct RandomState {
    k0: u64,
    k1: u64,
}

impl RandomState {
    /// Creates a new `RandomState`, seeded from the current time.
    pub fn new() -> Self {
        let seed = arceos_api::time::ax_wall_time().as_nanos() as u64;
        Self {
            k0: seed,
            k1: seed.rotate_left(32) ^ 0x9e37_79b9_7f4a_7c15,
        }
    }
}

impl Default for RandomState {
    fn default() -> Self {
        Self::new()
    }
}

impl BuildHasher for RandomState {
    type Hasher = DefaultHasher;

    #[allow(deprecated)]
    fn build_hasher(&self) -> DefaultHasher {
        DefaultHasher(SipHasher::new_with_keys(self.k0, self.k1))
    }
}

/// The default hasher used by [`HashMap`] (SipHash).
#[allow(deprecated)]
#[derive(Clone, Debug)]
pub struct DefaultHasher(SipHasher);

impl Hasher for DefaultHasher {
    fn write(&mut self, bytes: &[u8]) {
        self.0.write(bytes)
    }

    fn finish(&self) -> u64 {
        self.0.finish()
    }
}

/// A hash map, API-compatible with `std::collections::HashMap` for common use.
///
/// All methods of [`hashbrown::HashMap`] are available through `Deref`.
pub struct HashMap<K, V, S = RandomState>(hashbrown::HashMap<K, V, S>);

impl<K, V> HashMap<K, V, RandomState> {
    /// Creates an empty `HashMap`.
    pub fn new() -> Self {
        Self(hashbrown::HashMap::with_hasher(RandomState::new()))
    }

    /// Creates an empty `HashMap` with at least the given capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self(hashbrown::HashMap::with_capacity_and_hasher(
            capacity,
            RandomState::new(),
        ))
    }
}

impl<K, V, S: Default> Default for HashMap<K, V, S> {
    fn default() -> Self {
        Self(hashbrown::HashMap::with_hasher(S::default()))
    }
}

impl<K, V, S> Deref for HashMap<K, V, S> {
    type Target = hashbrown::HashMap<K, V, S>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<K, V, S> DerefMut for HashMap<K, V, S> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
