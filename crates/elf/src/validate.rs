//! Checks that a file is a 64-bit little-endian x86-64 ELF file, and reads files from disk.
// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use std::path::Path;

use object::Endianness;
use object::elf::FileHeader64;
use object::read::elf::FileHeader;

use crate::error::ElfError;

/// Check that 'data' is a 64-bit little-endian x86-64 ELF file whose header can be parsed.
///
/// In: the whole file as bytes. Out: 'Ok(())' if all checks pass.
/// Checks, in exactly this order; the first one that fails is returned:
/// 1. starts with the two bytes '#!': 'Script'
/// 2. does not start with '7F 45 4C 46' (this includes an empty file): 'NotElf'
/// 3. shorter than 20 bytes: 'Malformed("file ends inside the ELF header")'
/// 4. byte 4 is not 2 (2 means 64-bit): 'Not64Bit'
/// 5. byte 5 is not 1 (1 means little-endian), or the little-endian number in bytes 18 and 19
///    is not 62 (62 means x86-64): 'NotX86_64'
/// 6. the 'object' library cannot parse the header: 'Malformed(its message)'
///
/// The file type field (program, library, object file) is not checked on purpose:
/// an object file (.o) passes and gives empty lists. This is a documented limit.
pub fn validate_elf_bytes(data: &[u8]) -> Result<(), ElfError> {
    // 1. Scripts start with the shebang "#!"
    if data.starts_with(b"#!") {
        return Err(ElfError::Script);
    }
    // 2. No ELF magic (also catches empty input)
    if !data.starts_with(b"\x7fELF") {
        return Err(ElfError::NotElf);
    }
    // 3. Make sure data[19] exists before indexing
    if data.len() < 20 {
        return Err(ElfError::Malformed(
            "file ends inside the ELF header".to_string(),
        ));
    }
    // 4. EI_CLASS: 2 = 64-bit
    if data[4] != 2 {
        return Err(ElfError::Not64Bit);
    }
    // 5. EI_DATA: 1 = little-endian; e_machine: 62 = x86-64
    let machine = u16::from_le_bytes([data[18], data[19]]);
    if data[5] != 1 || machine != 62 {
        return Err(ElfError::NotX86_64);
    }
    // 6. Full header parse; object::Error converts to ElfError via `?`
    FileHeader64::<Endianness>::parse(data)?;
    Ok(())
}

/// Read a file from disk.
///
/// In: the path. Out: the bytes of the file. Fails: 'Io' with 'path' set to the argument.
pub fn read_elf_file(path: &Path) -> Result<Vec<u8>, ElfError> {
    std::fs::read(path).map_err(|source| ElfError::Io {
        path: path.to_path_buf(),
        source,
    })
}
