//! Finding shared libraries on this machine and reading the versions they define.
//!
//! Limit: ORCS only looks in a fixed list of directories. It does not read `/etc/ld.so.cache`,
//! `LD_LIBRARY_PATH` or the RPATH inside a program, which the real loader also uses.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use std::path::{Path, PathBuf};

use elf::validate::read_elf_file;
use elf::versions::defined_symbol_versions;

use crate::error::HostError;

/// The directories searched for a library, in this order, when no directory is given.
pub const DEFAULT_LIBRARY_DIRS: [&str; 7] = [
    "/lib/x86_64-linux-gnu",
    "/usr/lib/x86_64-linux-gnu",
    "/lib64",
    "/usr/lib64",
    "/lib",
    "/usr/lib",
    "/usr/local/lib",
];

/// Find a library file by name.
///
/// In: the file name (`libc.so.6`) and the directories to search, in order.
/// Out: `Some(dir.join(name))` for the FIRST directory in which that path is a file; `None` if no
/// directory has it. A directory that does not exist is skipped. A name containing `/` is never
/// searched and gives `None` (it is a path, not a library name).
/// Fails: never.
///
/// How to write it:
/// 1. If `name.contains('/')`, return `None` at once.
/// 2. `for dir in dirs` (in order): build the candidate path with `dir.join(name)`.
/// 3. If `candidate.is_file()`, return `Some(candidate)`: the first match wins. A directory that
///    does not exist simply gives `false`, so it needs no special code.
/// 4. After the loop, return `None`.
pub fn find_library(name: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    todo!("write this body from the doc comment above")
}

/// Read the version names a library file defines.
///
/// In: the path of the library file.
/// Out: as `elf::versions::defined_symbol_versions` (sorted, no duplicates, BASE skipped).
/// Fails: `HostError::Elf` if the file cannot be read or is not a 64-bit x86-64 ELF file.
///
/// How to write it:
/// 1. `read_elf_file(path)?` gives the bytes. `?` turns an `ElfError` into `HostError::Elf` by
///    itself, because of `#[from]` in `error.rs`.
/// 2. `defined_symbol_versions(&data)?` gives the list (same `?` conversion).
/// 3. Return `Ok(list)`. Three lines in total.
pub fn read_defined_versions(path: &Path) -> Result<Vec<String>, HostError> {
    todo!("write this body from the doc comment above")
}
