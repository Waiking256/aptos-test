## 2026-01-24 - [BitVec Iteration Performance]
**Learning:** Iterating bits by checking `is_set(i)` for every index is O(N) where N is total bits. For sparse bitvectors, iterating bytes and skipping zero bytes yields massive speedups (>10x) and avoids division/bounds check overhead.
**Action:** Always prefer byte-wise iteration with zero-byte skipping for BitVec iteration.
