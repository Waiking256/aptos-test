## 2025-10-27 - Hex Encoding Optimization
**Learning:** `format!("0x{}", hex::encode(bytes))` involves multiple allocations (one for the hex string, one for the final formatted string), which can be a significant bottleneck in hot paths. `hex::encode` alone allocates a new String.
**Action:** When performance matters, pre-allocate a String with known capacity and append hex characters manually using a lookup table. This can yield >3x speedups for standard inputs and >17x for specialized cases.
