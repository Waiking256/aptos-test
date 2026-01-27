## 2024-05-22 - [Optimizing Transaction Hashing]
**Learning:** `SignedTransaction::committed_hash` was cloning the transaction to wrap it in an enum just to hash it. This creates unnecessary allocations in a hot path. Optimization is possible by manually feeding the variant index and serializing the inner struct directly to the hasher.
**Action:** When hashing enum variants, check if constructing the enum requires expensive cloning. If so, manually drive the hasher with the variant index and inner data, but ALWAYS add a test ensuring the manual hash matches the canonical enum hash.
