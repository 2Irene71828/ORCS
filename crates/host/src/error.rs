//! The errors of the `host` crate.

use std::path::PathBuf;

use thiserror::Error;

/// Everything that can go wrong while reading facts about the machine.
#[derive(Debug, Error)]
pub enum HostError {
    /// A file could not be read. `path` is the file, `source` is the reason from the system.
    #[error("cannot read {}: {source}", .path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// The CPU information has no line whose name is exactly `flags` (for example an ARM machine).
    #[error("no \"flags\" line found in the CPU information")]
    NoCpuFlags,
    /// A library file is not a 64-bit x86-64 ELF file, or is damaged.
    #[error("{0}")]
    Elf(#[from] elf::error::ElfError),
}
