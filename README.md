# Engram Prefetch Simulator (Rust)

> **Status:** Early Prototype · **Target:** Host-Memory Prefetching for Engram Embeddings

## The Problem
DeepSeek's Engram architecture offloads massive embedding tables to host memory (CPU RAM) to save GPU VRAM. However, if the GPU has to wait for the CPU to fetch an embedding from RAM/SSD, it causes a massive latency penalty (GPU stall). 

While the Engram paper describes deterministic lookahead prefetching to solve this, the official open-source demo (`engram_demo_v1.py`) mocks this data flow and leaves the systems-level prefetch logic to the user. 

This Rust prototype explores the cache management side of that problem: **Given a constrained Host RAM budget, does lookahead prefetching reduce GPU stalls compared to on-demand fetching?**

## The Solution (Deliberately Narrow Scope)
This is a targeted Rust simulator that generates a synthetic stream of 10,000 token embeddings. It benchmarks two policies:
1. **On-Demand Fetching:** The GPU requests an embedding; if it's not in Host RAM, it stalls.
2. **Lookahead Prefetching:** The system looks at the upcoming token stream and pre-loads future embeddings into Host RAM before the GPU asks for them.

It uses an LRU (Least Recently Used) cache for Host RAM management to simulate a hard memory constraint.

## Architecture
- `src/main.rs` — Synthetic token generation and benchmark runner.
- `src/cache.rs` — Host RAM LRU cache management (hits vs. stalls).
- `src/prefetcher.rs` — Deterministic lookahead logic for pre-loading embeddings.
- **Dependencies:** `rand` for token stream generation, `lru` for memory management.

## Why Rust?
DeepSeek builds core infrastructure (like DSec) in Rust. Systems-level cache management requires strict memory safety. This prototype proves that prefetching logic can be implemented natively with zero Python/GIL overhead.

## Why This Matters (To Me)
I built this to complement my previous work on MoE Expert Residency (`deepseek-moe-expert-residency-rust`). Together, these prototypes explore the two sides of DeepSeek's inference memory hierarchy: dynamic expert routing (MoE) and static memory lookup (Engram). I am a third-year student in Botswana building systems tools to learn and contribute to the open-source AI infrastructure ecosystem.

## Roadmap
- [ ] Benchmark Lookahead=1 vs Lookahead=4 (finding the sweet spot).
- [ ] Integrate a real N-gram hashing function from the Engram paper.
- [ ] Add a penalty metric for "Cache Pollution" (evicting good memories for bad guesses).

---
**Author:** Theo Anold Gaopalelwe  
*Founder, AXIOMIQ Digital Innovations*  
[GitHub Profile](https://github.com/bida24-072)
