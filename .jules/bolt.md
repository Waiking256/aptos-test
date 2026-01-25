## 2024-05-23 - Unnecessary String allocations in API types
**Learning:** The `Transaction` enum in `aptos-api-types` provided a convenience method `vm_status()` that returned `String`, causing hidden allocations (clones) even when only a reference was needed (e.g., logging) or when the object was being consumed.
**Action:** When designing API wrappers or DTOs, always provide accessors that return references (`&str`, `&T`) alongside owned versions, or `into_` methods for consuming conversions, to allow consumers to avoid unnecessary clones.
