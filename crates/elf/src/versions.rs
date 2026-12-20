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
    validate_elf_bytes(data)?;

    let header = FileHeader64::<Endianness>::parse(data)?;
    let endian = header.endian()?;
    let sections = header.sections(endian, data)?;

    let mut entries = Vec::new();

    for section in sections.iter() {
        if let Some((mut verneed_iter, strtab_idx)) = section.gnu_verneed(endian, data)? {
            let strings = sections.strings(endian, data, strtab_idx)?;
            while let Some((verneed, mut aux_iter)) = verneed_iter.next()? {
                let lib_bytes = verneed.file(endian, strings)?;
                let library = std::str::from_utf8(lib_bytes).map_err(|e| {
                    ElfError::Malformed(format!("verneed library name is not UTF-8: {e}"))
                })?;
                while let Some(vernaux) = aux_iter.next()? {
                    let ver_bytes = vernaux.name(endian, strings)?;
                    let version = std::str::from_utf8(ver_bytes).map_err(|e| {
                        ElfError::Malformed(format!("vernaux version name is not UTF-8: {e}"))
                    })?;
                    entries.push(SymbolVersionEntry {
                        library: library.to_string(),
                        version: version.to_string(),
                        source: Source::StaticElf,
                    });
                }
            }
        }
    }

    entries.sort();
    entries.dedup();
    Ok(entries)
}
