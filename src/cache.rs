// src/cache.rs
// Simulates the Host RAM cache for Engram embeddings.

use lru::LruCache;
use std::num::NonZeroUsize;

pub struct HostCache {
    cache: LruCache<usize, usize>,
    pub hits: usize,
    pub misses: usize,
}

impl HostCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            cache: LruCache::new(NonZeroUsize::new(capacity).unwrap()),
            hits: 0,
            misses: 0,
        }
    }

    pub fn request_embedding(&mut self, embedding_id: usize) {
        if self.cache.get(&embedding_id).is_some() {
            self.hits += 1;
        } else {
            self.misses += 1;
            // Miss! Fetch from SSD and put into Host Cache
            self.cache.put(embedding_id, 1); // 1 represents the loaded weight
        }
    }

    // Used by the Prefetcher to load data before the GPU asks for it
    pub fn prefetch(&mut self, embedding_id: usize) {
        if !self.cache.contains(&embedding_id) {
            self.cache.put(embedding_id, 1);
        }
    }
}
