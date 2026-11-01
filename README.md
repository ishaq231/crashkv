# crashkv

A crash-safe key-value storage engine in Rust, built on an LSM tree.

[![CI](https://github.com/ishaq231/crashkv/actions/workflows/ci.yml/badge.svg)](https://github.com/ishaq231/crashkv/actions/workflows/ci.yml)

## Goal

Show, with measured evidence, that no acknowledged write is lost across thousands of simulated crashes (power loss and torn writes).

## Status

Early development (Digital Systems Project, UWE Bristol, 2026-27).

- [ ] Write-ahead log
- [ ] Memtable
- [ ] put / get / delete
- [ ] SSTable flush
- [ ] Recovery after kill and restart
- [ ] Compaction and benchmarks
- [ ] Crash harness (fake disk, seeded crash points, torn writes)
- [ ] Encryption at rest

## Architecture

```text
put/delete --> WAL (append + fsync) --> memtable --> SSTable flush
get ---------> memtable --> SSTables (newest first)
```

All file access goes through a `Storage` trait, so the real disk can be swapped for a fake disk that simulates crashes.

See `docs/decisions.md` for design choices and reasoning.

## Build and test

```bash
cargo build
cargo test --all
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## Usage

```bash
cargo run --bin cli
```

Library API (planned):

```rust
let mut db = Db::open("data/")?;
db.put(b"key", b"value")?;
let v = db.get(b"key")?;
db.delete(b"key")?;
```

## Roadmap

1. Core store (PIP, Jan 2027)
2. Compaction and benchmarks
3. Crash harness
4. Encryption at rest
5. Published crate and docs

## Out of scope

SQL layer, multi-threading and MVCC, key rotation, custom cryptography.

## Licence

MIT
