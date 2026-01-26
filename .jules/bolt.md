## 2025-10-24 - [BitVec Iteration Speedup]
**Learning:** `BitVec::iter_ones` was checking every bit individually using arithmetic operations (div/mod), which was $O(N)$ where N is number of bits. By iterating over bytes and using `leading_zeros()` (hardware intrinsic) to find set bits, we achieved a ~60x speedup in benchmarks.
**Action:** When implementing bit vector iterators, always iterate by the underlying chunk (byte/word) and use intrinsics like `leading_zeros` or `trailing_zeros` to find set bits, rather than checking each bit index.
