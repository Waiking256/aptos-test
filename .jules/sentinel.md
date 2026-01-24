## 2024-05-22 - Insecure Private Key Storage
**Vulnerability:** Private keys were being saved to disk using default file permissions (`File::create`), resulting in files readable by other users on the system (depending on umask).
**Learning:** `std::fs::File::create` does not allow setting file mode (permissions) atomically. On Unix, `OpenOptionsExt` must be used to set mode `0o600`.
**Prevention:** Always use `OpenOptions` with `.mode(0o600)` when creating files containing sensitive material (keys, secrets).
