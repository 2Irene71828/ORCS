//! The CPU flags of this machine, read from `/proc/cpuinfo` (or from a sample file in tests).
//!
//! `/proc/cpuinfo` has one block of lines per logical CPU. On x86 each block has a line
//! `flags : fpu sse sse2 ... avx2` listing the features that CPU has, as lowercase words.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

// `BTreeSet<String>` is a set of texts, from Rust's standard library:
// - a set holds each value at most once: inserting "sse2" twice keeps one "sse2";
// - it keeps its values sorted, so printing or comparing two sets gives the same order every time;
// - `BTreeSet::new()` makes an empty set, `set.insert(word)` adds a word, `set.contains("avx2")`
//   answers true or false, and `for word in set` visits the words in sorted order.
// Why here: the question ORCS asks is "is avx2 in the flags?" and the answer must not depend on
// the order or on repeats in /proc/cpuinfo. A `Vec<String>` could do it, but every function would
// then need extra code to sort and to remove repeats, which is exactly what a set does by itself.
use std::collections::BTreeSet;
use std::path::Path;

use crate::error::HostError;

/// Find the CPU flags that every logical CPU has.
///
/// In: the whole text of a cpuinfo file.
/// Out: the set of words that appear in EVERY flags line (the intersection), so a flag that only
/// some CPUs have is left out. A line is a flags line when the text before its first `:`, with
/// spaces and tabs removed from both ends, is exactly `flags` (so `vmx flags` is not one). The
/// words are the text after that `:`, split at spaces and tabs.
/// Fails: `HostError::NoCpuFlags` if no line is a flags line.
///
/// Tip: `line.split_once(':')` gives `Some((before, after))` at the first `:`, or `None`.
///
/// How to write it:
/// 1. Keep `let mut common: Option<BTreeSet<String>> = None;` (`None` = no flags line seen yet).
/// 2. Loop over `text.lines()`. Use `split_once(':')`; skip the line (`continue`) if there is no
///    `:` or if the part before it, trimmed with `trim_matches([' ', '\t'])`, is not `flags`.
/// 3. Put the words after the `:` into a new set (`split([' ', '\t'])`, skip empty words). If
///    `common` is `None`, it becomes this set; else keep only the words of `common` that the new
///    set `contains` (loop over the old set, insert the kept words into a fresh set).
/// 4. After the loop, `match common`: `Some(flags)` gives `Ok(flags)`, `None` gives
///    `Err(HostError::NoCpuFlags)`.
pub fn parse_cpuinfo_flags(text: &str) -> Result<BTreeSet<String>, HostError> {
    todo!("write this body from the doc comment above")
}

/// Read a cpuinfo file and find the CPU flags that every logical CPU has.
///
/// In: the path of the file (`/proc/cpuinfo` on a real machine).
/// Out: as `parse_cpuinfo_flags`.
/// Fails: `HostError::Io` with this path if the file cannot be read; otherwise as
/// `parse_cpuinfo_flags`.
///
/// How to write it:
/// 1. `std::fs::read_to_string(path)` reads the whole file as one `String`.
/// 2. `match` it. On `Err(source)`, return `Err(HostError::Io { path, source })`, with `path` given
///    as `path.to_path_buf()` (the error keeps its own copy of the path).
/// 3. On `Ok(text)`: return `parse_cpuinfo_flags(&text)` as it is (its error passes through).
pub fn read_cpu_flags(path: &Path) -> Result<BTreeSet<String>, HostError> {
    todo!("write this body from the doc comment above")
}
