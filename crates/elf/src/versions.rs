//! The symbol versions an executable requires from its libraries.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use object::Endianness;
use object::elf::FileHeader64;
use object::read::elf::FileHeader;
use schema::model::{Source, SymbolVersionEntry};

use crate::error::ElfError;
use crate::validate::validate_elf_bytes;

/// List the symbol versions an executable requires (the "version needs" section).
///
/// In: the whole file as bytes. Out: one 'SymbolVersionEntry { library, version, source:
/// Source::StaticElf }' for every version listed in the version-needs section, where 'library'
/// is the file name of the library the group belongs to ('libc.so.6') and 'version' is the
/// version name ('GLIBC_2.34'). Sorted as text and without duplicates: 'GLIBC_2.34' comes
/// before 'GLIBC_2.4'. No version-needs section gives an empty list.
/// Fails: as 'needed_libraries'.
pub fn required_symbol_versions(data: &[u8]) -> Result<Vec<SymbolVersionEntry>, ElfError> {
    todo!("write this body from the doc comment above")
}
