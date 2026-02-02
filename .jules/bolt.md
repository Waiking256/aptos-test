## 2024-05-22 - [Environment Limitations & String Optimization]
**Learning:** The development environment cannot build the  crate (v0.16.20) due to a clang segfault, which blocks verification of  and . Optimization efforts must pivot to independent crates like .
**Action:** When planning optimizations in this repo, first check dependencies on  and prefer optimizing "leaf" crates or core types that don't depend on the crypto stack if the environment is restricted.

## 2024-05-22 - [AccountAddress Stringification]
**Learning:**  was allocating multiple intermediate strings (hex encoding -> trim -> string -> format). Since address formatting is a hot path for logging/API, manual hex writing to a pre-allocated String is significantly more efficient.
**Action:** Replace  +  chains with manual byte iteration and  when formatting fixed-size types.
## 2024-05-22 - [Environment Limitations & String Optimization]
**Learning:** The development environment cannot build the `ring` crate (v0.16.20) due to a clang segfault, which blocks verification of `aptos-types` and `aptos-crypto`. Optimization efforts must pivot to independent crates like `move-core-types`.
**Action:** When planning optimizations in this repo, first check dependencies on `ring` and prefer optimizing "leaf" crates or core types that don't depend on the crypto stack if the environment is restricted.

## 2024-05-22 - [AccountAddress Stringification]
**Learning:** `AccountAddress::to_standard_string` was allocating multiple intermediate strings (hex encoding -> trim -> string -> format). Since address formatting is a hot path for logging/API, manual hex writing to a pre-allocated String is significantly more efficient.
**Action:** Replace `hex::encode` + `format!` chains with manual byte iteration and `String::with_capacity` when formatting fixed-size types.
