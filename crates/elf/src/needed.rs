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
    validate_elf_bytes(data)?;

    let header = FileHeader64::<Endianness>::parse(data)?;
    let endian = header.endian()?;
    let sections = header.sections(endian, data)?;

    let mut entries = Vec::new();

    for section in sections.iter() {
        if let Some((dynamic, strtab_idx)) = section.dynamic(endian, data)? {
            let strings = sections.strings(endian, data, strtab_idx)?;
            for entry in dynamic {
                let tag: u64 = entry.d_tag(endian);
                if tag == u64::from(DT_NULL) {
                    break;
                }
                if tag == u64::from(DT_NEEDED) {
                    let raw_name = entry.string(endian, strings)?;
                    let name = std::str::from_utf8(raw_name).map_err(|e| {
                        ElfError::Malformed(format!("DT_NEEDED name is not UTF-8: {e}"))
                    })?;
                    entries.push(LibraryEntry {
                        name: name.to_string(),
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
