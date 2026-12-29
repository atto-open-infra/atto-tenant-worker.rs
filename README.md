# atto-tenant-worker.rs

Gate Linux worker launches on executable identity and host qualification.

## Scope

Use only a trusted, immutable Linux executable. The host must qualify the placement before calling launch. The launcher checks the digest on the opened file, clears the environment and sets no_new_privs. It does not enforce namespaces, cgroups, seccomp, host IPC or CPU isolation. The returned child belongs to the supervisor.

## Verification

Linux and Rust 1.96 were used for the initial tests. This crate has no sibling repository dependencies.

Run `cargo test --locked` from this directory. This is a reference implementation. Production multi-tenant isolation and Spectre protection remain unqualified.
