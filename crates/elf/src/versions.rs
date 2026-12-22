//! The symbol versions an executable requires from its libraries.

use object::Endianness;
use object::elf::FileHeader64;
use object::read::elf::FileHeader;
use schema::model::{Source, SymbolVersionEntry};

use crate::error::ElfError;
use crate::validate::validate_elf_bytes;

/// List the symbol versions an executable requires (the "version needs" section).
///
/// In: the whole file as bytes. Out: one `SymbolVersionEntry { library, version, source:
/// Source::StaticElf }` for every version listed in the version-needs section, where `library`
/// is the file name of the library the group belongs to (`libc.so.6`) and `version` is the
/// version name (`GLIBC_2.34`). Sorted as text and without duplicates: `GLIBC_2.34` comes
/// before `GLIBC_2.4`. No version-needs section gives an empty list.
/// Fails: as `needed_libraries`.
pub fn required_symbol_versions(data: &[u8]) -> Result<Vec<SymbolVersionEntry>, ElfError> {
    validate_elf_bytes(data)?;
    let header = FileHeader64::<Endianness>::parse(data)?;
    let endian = header.endian()?;
    let sections = header.sections(endian, data)?;
    let mut versions = Vec::new();
    if let Some((mut groups, link)) = sections.gnu_verneed(endian, data)? {
        let strings = sections.strings(endian, data, link)?;
        while let Some((group, mut aux_iter)) = groups.next()? {
            let library = String::from_utf8_lossy(group.file(endian, strings)?).to_string();
            while let Some(aux) = aux_iter.next()? {
                let version = String::from_utf8_lossy(aux.name(endian, strings)?).to_string();
                versions.push(SymbolVersionEntry {
                    library: library.clone(),
                    version,
                    source: Source::StaticElf,
                });
            }
        }
    }
    versions.sort();
    versions.dedup();
    Ok(versions)
}

/// List the version names a library defines (the "version definitions" section), for example
/// `GLIBC_2.34` for a C library that provides it.
///
/// In: the whole file as bytes.
/// Out: the version names, sorted as text, without duplicates. The first definition has the
/// flag BASE and is named like the file itself (`libc.so.6`); it is not a version and is skipped.
/// Of each definition only the first name counts; the names after it are its parents and are
/// ignored. A file with no version definitions (every normal program) gives an empty list.
/// Fails: as `needed_libraries`.
/// Tip: it works like `required_symbol_versions`, but uses `sections.gnu_verdef(endian, data)?`.
/// Each definition has flags: `definition.vd_flags.get(endian).contains(object::elf::VER_FLG_BASE)`
/// is `true` for the BASE one.
///
/// How to write it:
/// 1. Start exactly like `required_symbol_versions`: `validate_elf_bytes`, parse the header, get
///    `endian` and `sections`, make an empty `versions` list.
/// 2. `if let Some((mut definitions, link)) = sections.gnu_verdef(endian, data)?`: no table (a
///    normal program) skips the block and gives an empty list. Read the names with
///    `sections.strings(endian, data, link)?`.
/// 3. `while let Some((definition, mut aux_iter)) = definitions.next()?`: `continue` if the
///    definition has the BASE flag; else take only the first name with
///    `if let Some(aux) = aux_iter.next()?` and push it as a `String`
///    (`String::from_utf8_lossy(..).to_string()`, as in `required_symbol_versions`).
/// 4. After the loop: `versions.sort()`, `versions.dedup()`, return `Ok(versions)`.
// SKELETON: remove the next line when this function is finished.
#[allow(unused_variables)]
pub fn defined_symbol_versions(data: &[u8]) -> Result<Vec<String>, ElfError> {
    todo!("write this body from the doc comment above")
}
