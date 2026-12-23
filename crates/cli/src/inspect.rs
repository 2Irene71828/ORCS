//! 'orcs inspect': the static part of a specification.

use elf::error::ElfError;
use elf::needed::needed_libraries;
use elf::validate::read_elf_file;
use elf::versions::required_symbol_versions;
use schema::io::specification_to_json;
use schema::model::Specification;

use crate::args::InspectArgs;

/// Build the specification that can be read from the file alone.
///
/// In: the executable's file name (no directory) and the whole file as bytes.
/// Out: 'Specification::new(executable_name)' with 'libraries' from 'needed_libraries' and
/// 'symbol_versions' from 'required_symbol_versions'. 'cpu_features' and 'syscalls' stay empty
/// (Week 9 fills 'cpu_features' here).
/// Fails: whatever the two 'elf' functions return.
pub fn build_static_specification(
    executable_name: &str,
    data: &[u8],
) -> Result<Specification, ElfError> {
    let mut spec = Specification::new(executable_name);
    spec.libraries = needed_libraries(data)?;
    spec.symbol_versions = required_symbol_versions(data)?;
    Ok(spec)
}

/// Run 'orcs inspect'.
///
/// In: the parsed arguments. Out: the text to print on standard output (JSON, ending with a
/// newline). Fails with the one-line message to print on standard error, without 'orcs: error:'.
/// Steps: 1. the file name of the path; none is an error 'no file name in <path>'.
/// 2. 'read_elf_file'; its error text already names the path.
/// 3. 'build_static_specification'; an error becomes '<path>: <error>'.
/// 4. 'specification_to_json'.
pub fn run(args: &InspectArgs) -> Result<String, String> {
    let file_name = args
        .executable
        .file_name()
        .ok_or_else(|| format!("no file name in {}", args.executable.display()))?;
    let executable_name = file_name.to_string_lossy();
    let bytes = read_elf_file(&args.executable).map_err(|error| error.to_string())?;
    let spec = build_static_specification(&executable_name, &bytes)
        .map_err(|error| format!("{}: {error}", args.executable.display()))?;
    specification_to_json(&spec).map_err(|error| error.to_string())
}
