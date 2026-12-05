//! The disk that blobs in flight take under `blob_cache.directory` (D205, D244): the blob cache's writes, which count
//! their bytes as they write them, never refused, while the cache evicts what it keeps to make room.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// The bound and what is claimed of it; a handle, cheap to clone.
#[derive(Clone, Debug)]
pub struct Space(Arc<Inner>);

#[derive(Debug)]
struct Inner {
    max: AtomicU64,
    claimed: AtomicU64,
}

impl Space {
    /// A space of `max` bytes, none claimed.
    #[must_use]
    pub fn new(max: u64) -> Self {
        Self(Arc::new(Inner {
            max: AtomicU64::new(max),
            claimed: AtomicU64::new(0),
        }))
    }

    /// The bound.
    #[must_use]
    pub fn max(&self) -> u64 {
        self.0.max.load(Ordering::Relaxed)
    }

    /// Changes the bound (`blob_cache.max_size` reloads live, D30).
    pub fn set_max(&self, max: u64) {
        self.0.max.store(max, Ordering::Relaxed);
    }

    /// The bytes claimed now.
    #[must_use]
    pub fn claimed(&self) -> u64 {
        self.0.claimed.load(Ordering::Relaxed)
    }

    /// A claim of nothing, which [`Claim::add`] grows past the bound if it must.
    #[must_use]
    pub fn count(&self) -> Claim {
        Claim {
            space: self.clone(),
            bytes: 0,
        }
    }
}

/// Bytes claimed of a [`Space`], given back when it drops.
#[derive(Debug)]
pub struct Claim {
    space: Space,
    bytes: u64,
}

impl Claim {
    /// Claims `more` bytes, past the bound if it must.
    pub fn add(&mut self, more: u64) {
        self.space.0.claimed.fetch_add(more, Ordering::Relaxed);
        self.bytes += more;
    }

    /// The bytes it holds.
    #[must_use]
    pub const fn bytes(&self) -> u64 {
        self.bytes
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        self.space
            .0
            .claimed
            .fetch_sub(self.bytes, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests;
