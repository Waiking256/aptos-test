## 2024-05-22 - [Optimized Hex Encoding]
**Learning:** `format!("{:02x}", byte)` inside a loop is extremely inefficient due to multiple allocations and formatting overhead.
**Action:** Use `hex::encode` or a static lookup table for converting byte slices to hex strings. This yielded a ~7x speedup in benchmarks.
