## 2026-02-06 - Avoid bcs::to_bytes for Fixed Types
**Learning:** `bcs::to_bytes` on fixed-size types (like `AccountAddress` or `u64`) allocates a new `Vec`, which is expensive in hot paths. For these types, BCS serialization is simply the raw bytes (little-endian for integers).
**Action:** Use `as_ref()`, `to_le_bytes()`, and `Vec::with_capacity` + `extend_from_slice` to construct byte buffers without intermediate allocations.
