use std::path::PathBuf;

use test_support::test_fixture_path;
use verifier::check::{VerifyEnv, judge_symbol_version};
use verifier::report::Verdict;

/// An environment with one library directory and no real cpuinfo.
fn env_with_dir(dir: PathBuf) -> VerifyEnv {
    VerifyEnv {
        cpuinfo_path: PathBuf::from("/nonexistent"),
        library_dirs: vec![dir],
    }
}

/// Absolute path of test_sysfiles/<name>.
fn sysfiles(name: &str) -> PathBuf {
    test_fixture_path(&format!("test_sysfiles/{name}"))
}

/// GLIBC_2.2.5 of libc.so.6 with test_lib_old: Satisfied, evidence "<path> defines GLIBC_2.2.5".
#[test]
fn test_old_libc_satisfies_glibc_2_2_5() {
    let env = env_with_dir(sysfiles("test_lib_old"));
    let path = sysfiles("test_lib_old/libc.so.6");
    assert_eq!(
        judge_symbol_version("libc.so.6", "GLIBC_2.2.5", &env),
        (
            Verdict::Satisfied,
            format!("{} defines GLIBC_2.2.5", path.display())
        )
    );
}

/// GLIBC_2.34 of libc.so.6 with test_lib_old: Missing, evidence
/// "<path> defines only: GLIBC_2.2.5, GLIBC_2.31".
#[test]
fn test_old_libc_misses_glibc_2_34() {
    let env = env_with_dir(sysfiles("test_lib_old"));
    let path = sysfiles("test_lib_old/libc.so.6");
    assert_eq!(
        judge_symbol_version("libc.so.6", "GLIBC_2.34", &env),
        (
            Verdict::Missing,
            format!("{} defines only: GLIBC_2.2.5, GLIBC_2.31", path.display())
        )
    );
}

/// GLIBC_2.34 of libc.so.6 with test_lib_new: Satisfied.
#[test]
fn test_new_libc_satisfies_glibc_2_34() {
    let env = env_with_dir(sysfiles("test_lib_new"));
    let (verdict, _) = judge_symbol_version("libc.so.6", "GLIBC_2.34", &env);
    assert_eq!(verdict, Verdict::Satisfied);
}

/// libm.so.6 is not in test_lib_old, so its version cannot be read: Unknown (not Missing),
/// evidence "libm.so.6 not found in the library directories, so its versions cannot be read".
#[test]
fn test_library_not_found_gives_unknown() {
    let env = env_with_dir(sysfiles("test_lib_old"));
    assert_eq!(
        judge_symbol_version("libm.so.6", "GLIBC_2.2.5", &env),
        (
            Verdict::Unknown,
            "libm.so.6 not found in the library directories, so its versions cannot be read"
                .to_string()
        )
    );
}

/// A file named libc.so.6 that is not ELF gives Unknown, and the evidence starts with
/// "cannot read versions of ". The file is made in a new folder under std::env::temp_dir()
/// (the folder name contains the process id, so two test runs never share it).
#[test]
fn test_non_elf_library_gives_unknown() {
    let dir = std::env::temp_dir().join(format!("test_orcs_non_elf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("libc.so.6"), "this is not an ELF file\n").unwrap();
    let env = env_with_dir(dir.clone());
    let (verdict, evidence) = judge_symbol_version("libc.so.6", "GLIBC_2.34", &env);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(verdict, Verdict::Unknown);
    assert!(evidence.starts_with("cannot read versions of "));
}
