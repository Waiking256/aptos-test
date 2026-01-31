## 2024-05-23 - [Avoid String cloning in Transaction API]
**Learning:** The `Transaction` enum in `api/types` had a `vm_status()` method that always cloned a String, even when just checking the status.
**Action:** Added `vm_status_ref()` (returns `&str`) and `into_vm_status()` (consumes `self`) to allow zero-allocation access. Prefer these new methods in hot paths.
