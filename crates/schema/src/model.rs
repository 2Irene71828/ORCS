//! The types of the specification file. The order of the fields in each struct is part of the
//! design: it is the order in the JSON file and, through the derived 'Ord', the sort order.
//! Do not reorder fields.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Version of the file format that this program writes and reads.
pub const SCHEMA_VERSION: u32 = 1;

/// Where an entry came from. In the JSON file: '"static_elf"' or '"observed"'.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// Read from the executable file without running it.
    StaticElf,
    /// Seen while the program ran.
    Observed,
}

impl Source {
    /// The same text as in the JSON file: '"static_elf"' or '"observed"'.
    ///
    /// In: nothing. Out: the text. Fails: never.
    pub fn as_str(&self) -> &'static str {
        match self {
            Source::StaticElf => "static_elf",
            Source::Observed => "observed",
        }
    }
}

/// A shared library the program needs, for example 'libc.so.6'.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LibraryEntry {
    pub name: String,
    pub source: Source,
}

/// A version the program needs from a library, for example 'libc.so.6' and 'GLIBC_2.34'.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SymbolVersionEntry {
    pub library: String,
    pub version: String,
    pub source: Source,
}

/// A CPU feature, for example 'AVX2', and the matching word in the 'flags' line of
/// '/proc/cpuinfo' ('avx2'). 'None' means ORCS does not know that word; it is 'null' in JSON.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CpuFeatureEntry {
    pub feature: String,
    pub cpuinfo_flag: Option<String>,
    pub source: Source,
}

/// How many times a system call ended with one result. 'errno' 0 means success, 9 means 'EBADF'.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SyscallResult {
    pub errno: u32,
    pub count: u64,
}

/// One system call: its number, its name, how many times it was made, and the results.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SyscallEntry {
    pub number: u32,
    pub name: String,
    pub calls: u64,
    pub results: Vec<SyscallResult>,
    pub source: Source,
}

/// The whole specification file. 'executable' is the file name only, never a directory path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Specification {
    pub schema_version: u32,
    pub executable: String,
    pub libraries: Vec<LibraryEntry>,
    pub symbol_versions: Vec<SymbolVersionEntry>,
    pub cpu_features: Vec<CpuFeatureEntry>,
    pub syscalls: Vec<SyscallEntry>,
}

impl Specification {
    /// An empty specification for one executable.
    ///
    /// In: the executable's file name. Out: 'schema_version' = 'SCHEMA_VERSION', 'executable'
    /// copied from the argument, all four lists empty. Fails: never.
    pub fn new(executable: &str) -> Specification {
        Specification {
            schema_version: SCHEMA_VERSION,
            executable: executable.to_string(),
            libraries: Vec::new(),
            symbol_versions: Vec::new(),
            cpu_features: Vec::new(),
            syscalls: Vec::new(),
        }
    }
}
