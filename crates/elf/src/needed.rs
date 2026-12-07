//! The shared libraries an executable needs (the 'DT_NEEDED' entries).
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use object::Endianness;
use object::elf::{DT_NEEDED, FileHeader64};
use object::read::elf::FileHeader;
use schema::model::{LibraryEntry, Source};

use crate::error::ElfError;
use crate::validate::validate_elf_bytes;

/// List the shared libraries an executable needs.
///
/// In: the whole file as bytes. Out: one 'LibraryEntry { name, source: Source::StaticElf }'
/// for every 'DT_NEEDED' entry of the dynamic section, sorted and without duplicates.
/// A static program has no dynamic section and gives an empty list.
/// Fails: whatever 'validate_elf_bytes' returns (it is called first);
/// 'Malformed' for any error returned by 'object'.
pub fn needed_libraries(data: &[u8]) -> Result<Vec<LibraryEntry>, ElfError> {
    todo!("write this body from the doc comment above")
}
