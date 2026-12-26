use std::collections::BTreeSet;
use std::path::Path;

use host::cpu::{parse_cpuinfo_flags, read_cpu_flags};
use host::error::HostError;
use test_support::test_fixture_path;

/// The flags read from a sample file in test_sysfiles/.
fn sample_flags(name: &str) -> Result<BTreeSet<String>, HostError> {
    read_cpu_flags(&test_fixture_path(&format!("test_sysfiles/{name}")))
}

/// Turn a list of words into a set, to compare with a result.
fn set_of(words: &[&str]) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for word in words {
        set.insert(word.to_string());
    }
    set
}

/// test_cpuinfo_avx2.txt gives exactly the 8 flags of its flags lines, avx2 among them.
#[test]
fn test_flags_of_avx2_sample() {
    let expected = set_of(&[
        "fpu", "sse", "sse2", "pni", "ssse3", "popcnt", "avx", "avx2",
    ]);
    assert_eq!(sample_flags("test_cpuinfo_avx2.txt").unwrap(), expected);
}

/// test_cpuinfo_no_avx2.txt gives the 6 flags up to popcnt; avx2 is not in the set.
#[test]
fn test_flags_of_no_avx2_sample() {
    let flags = sample_flags("test_cpuinfo_no_avx2.txt").unwrap();
    assert_eq!(
        flags,
        set_of(&["fpu", "sse", "sse2", "pni", "ssse3", "popcnt"])
    );
    assert!(!flags.contains("avx2"));
}

/// test_cpuinfo_mixed.txt: CPU 0 has avx2, CPU 1 does not, so the result is only sse2 and popcnt.
#[test]
fn test_mixed_sample_uses_intersection() {
    assert_eq!(
        sample_flags("test_cpuinfo_mixed.txt").unwrap(),
        set_of(&["sse2", "popcnt"])
    );
}

/// test_cpuinfo_no_flags.txt (an ARM machine: `Features`, no `flags`) gives Err(NoCpuFlags).
#[test]
fn test_sample_without_flags_line_is_error() {
    match sample_flags("test_cpuinfo_no_flags.txt") {
        Err(HostError::NoCpuFlags) => {}
        other => panic!("expected Err(HostError::NoCpuFlags), got {other:?}"),
    }
}

/// The text "flags\t\t: sse2 avx2\n" (tabs before the colon, as in the real file) gives sse2 and avx2.
#[test]
fn test_tab_before_colon_is_accepted() {
    assert_eq!(
        parse_cpuinfo_flags("flags\t\t: sse2 avx2\n").unwrap(),
        set_of(&["sse2", "avx2"])
    );
}

/// A line named "vmx flags" is not a flags line: text with only "vmx flags : ept vpid" and
/// "flags : sse2" gives just sse2.
#[test]
fn test_vmx_flags_line_is_ignored() {
    let text = "vmx flags\t: ept vpid\nflags\t\t: sse2\n";
    assert_eq!(parse_cpuinfo_flags(text).unwrap(), set_of(&["sse2"]));
}

/// A path that does not exist gives Err(HostError::Io) whose path is that path.
#[test]
fn test_missing_file_is_io_error() {
    let path = Path::new("/nonexistent/test_cpuinfo");
    match read_cpu_flags(path) {
        Err(HostError::Io {
            path: error_path, ..
        }) => assert_eq!(error_path, path),
        other => panic!("expected Err(HostError::Io), got {other:?}"),
    }
}

/// The real /proc/cpuinfo of this computer has sse2 (every x86-64 CPU has it). Ignored because it
/// depends on the computer: run it with `cargo test -- --ignored`.
#[test]
#[ignore]
fn test_real_cpuinfo_has_sse2() {
    let flags = read_cpu_flags(Path::new("/proc/cpuinfo")).unwrap();
    assert!(flags.contains("sse2"));
}
