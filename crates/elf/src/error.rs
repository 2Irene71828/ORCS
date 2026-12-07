//! The one error type of the 'elf' crate.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use std::path::PathBuf;

/// Everything that can go wrong when reading and checking an ELF file.
#[derive(Debug, thiserror::Error)]
pub enum ElfError {
    /// The file could not be read. 'path' is the path that was given to the function.
    #[error("cannot read {}: {source}", .path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// The file starts with '#!': a script, which the system runs through an interpreter.
    #[error("file is a script (starts with #!), not an ELF executable")]
    Script,
    /// The file does not start with the four ELF identification bytes (or is empty).
    #[error("file is not an ELF file")]
    NotElf,
    /// The ELF file is 32-bit.
    #[error("ELF file is not 64-bit")]
    Not64Bit,
    /// The ELF file is not little-endian x86-64.
    #[error("ELF file is not for x86-64")]
    NotX86_64,
    /// The file claims to be ELF but its contents cannot be read.
    #[error("ELF file is malformed: {0}")]
    Malformed(String),
}

/// Any error returned by the 'object' library means the file is malformed.
/// This lets '?' convert it automatically.
impl From<object::Error> for ElfError {
    fn from(error: object::Error) -> ElfError {
        ElfError::Malformed(error.to_string())
    }
}
