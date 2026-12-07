# ORCS: Observed Runtime Capability Specification

ORCS reads a Linux program and writes down, in one JSON file (the *specification*), what the program needs from the machine: libraries, library versions, CPU features, system calls. Later, on another machine, it checks the file and reports what is missing.

This repository is a Rust workspace (several crates built together). Work on **Phase 1: static ELF analysis** uses three crates:

| Folder | What it is | Phase |
|---|---|---|
| `crates/schema` | the types of the specification file; reading and writing the JSON | 1 |
| `crates/elf` | reads an ELF file: libraries and symbol versions | 1 |
| `crates/cli` | the `orcs` command | 1 |
| `crates/isa`, `crates/host`, `crates/runtime`, `crates/verifier` | empty for now | later |
| `tests/test_support` | helpers used only by tests | 1 |
| `tests/test_integration` | empty for now | later |
| `tests/test_fixtures` | sample programs to inspect (C sources, build script, built files) | 1 |
| `tests/test_regression` | expected outputs, checked by hand against `readelf` | 1 |

Every file under Phase 1 has comments saying what it is for. Every function has a comment saying its inputs, its outputs and when it fails. Replace each `todo!(...)` with real code that does exactly what the comment says.

## Commands (run in the repository root, on Ubuntu)

```bash
cargo build                  # compile everything
cargo test --workspace       # run all tests
cargo fmt --all              # format code
cargo clippy --workspace --all-targets -- -D warnings   # style and mistake checker
```

## Rules

- Everything used only for testing starts with `test_` (folders, files, functions).
- `unwrap()` and `expect()` are allowed only in test code and `tests/test_support`.
- Write every line yourself and be able to explain it. Keep code minimal.
