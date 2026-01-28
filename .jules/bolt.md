## 2026-01-28 - [Optimizing Hash Generation for Enums]
**Learning:** `Transaction::hash()` (derived via `CryptoHasher`) serializes the entire enum. For large inner types like `UserTransaction(SignedTransaction)`, wrapping and hashing clones the inner data.
**Action:** Use `TransactionHasher` manually. Update with variant index (`0u8`) and use `bcs::serialize_into` to hash the inner type directly, avoiding allocation.
