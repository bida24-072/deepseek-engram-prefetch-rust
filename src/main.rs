mod cache;
mod prefetcher;

use cache::HostCache;
use rand::Rng;

fn main() {
    println!("--- Engram Host Prefetch Simulator ---");
    
    // 1. Setup the Host RAM Constraint (e.g., 100 embeddings fit in RAM)
    let cache_capacity = 100;
    // 2. Generate a synthetic token stream of 10,000 tokens
    let token_stream_length = 10_000;
    let mut rng = rand::thread_rng();
    let mut token_stream = Vec::with_capacity(token_stream_length);
    
    for _ in 0..token_stream_length {
        // Simulating text patterns (e.g., words repeating in local clusters)
        // We generate random embedding IDs from 0 to 500
        token_stream.push(rng.gen_range(0..500));
    }

    // --- Benchmark 1: Dumb On-Demand Fetching (No Prefetch) ---
    let mut dumb_cache = HostCache::new(cache_capacity);
    for &embedding in &token_stream {
        dumb_cache.request_embedding(embedding);
    }

    // --- Benchmark 2: Smart Prefetching (Lookahead = 2 tokens) ---
    let mut smart_cache = HostCache::new(cache_capacity);
    // Note: We pass &mut smart_cache into the prefetcher
    prefetcher::run_prefetch_lookahead(&token_stream, 2, &mut smart_cache);

    // --- Results ---
    println!("\n=== Benchmark Results (10,000 Tokens) ===");
    println!("Host RAM Capacity: {} embeddings\n", cache_capacity);
    
    println!("On-Demand (No Prefetch):");
    println!("  Hits:   {}", dumb_cache.hits);
    println!("  Misses: {} (GPU Stalls)", dumb_cache.misses);

    println!("\nSmart Lookahead Prefetch:");
    println!("  Hits:   {}", smart_cache.hits);
    println!("  Misses: {} (GPU Stalls)", smart_cache.misses);

    let improvement = ((dumb_cache.misses as f64 - smart_cache.misses as f64) / dumb_cache.misses as f64) * 100.0;
    println!("\nStall Reduction: {:.2}%", improvement);
}
