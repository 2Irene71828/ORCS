//! The shared libraries an executable needs (the `DT_NEEDED` entries).

use object::Endianness;
use object::elf::{DT_NEEDED, FileHeader64};
use object::read::elf::FileHeader;
use schema::model::{LibraryEntry, Source};

use crate::error::ElfError;
use crate::validate::validate_elf_bytes;

/// List the shared libraries an executable needs.
///
/// In: the whole file as bytes. Out: one `LibraryEntry { name, source: Source::StaticElf }`
/// for every `DT_NEEDED` entry of the dynamic section, sorted and without duplicates.
/// A static program has no dynamic section and gives an empty list.
/// Fails: whatever `validate_elf_bytes` returns (it is called first);
/// `Malformed` for any error returned by `object`.
pub fn needed_libraries(data: &[u8]) -> Result<Vec<LibraryEntry>, ElfError> {
    validate_elf_bytes(data)?;
    let header = FileHeader64::<Endianness>::parse(data)?;
    let endian = header.endian()?;
    let sections = header.sections(endian, data)?;
    let table = sections.dynamic_table(endian, data)?;
    let mut libraries = Vec::new();
    for entry in table.iter() {
        if entry.tag == DT_NEEDED {
            let name = String::from_utf8_lossy(table.string(entry)?).to_string();
            libraries.push(LibraryEntry {
                name,
                source: Source::StaticElf,
            });
        }
    }
    libraries.sort();
    libraries.dedup();
    Ok(libraries)
}
