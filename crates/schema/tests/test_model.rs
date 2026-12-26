use schema::model::{SCHEMA_VERSION, Source, Specification};

/// Specification::new("prog"): schema_version equals SCHEMA_VERSION, executable is "prog", all four lists are empty.
#[test]
fn test_new_sets_version_and_empty_lists() {
    let spec = Specification::new("prog");
    assert_eq!(spec.schema_version, SCHEMA_VERSION);
    assert_eq!(spec.executable, "prog");
    assert!(spec.libraries.is_empty());
    assert!(spec.symbol_versions.is_empty());
    assert!(spec.cpu_features.is_empty());
    assert!(spec.syscalls.is_empty());
}

/// For both variants of Source, as_str() equals the JSON text of that variant with the two quote marks removed (get the JSON text with serde_json::to_string).
#[test]
fn test_source_as_str_matches_json_text() {
    for source in [Source::StaticElf, Source::Observed] {
        let json = serde_json::to_string(&source).unwrap();
        assert_eq!(json.replace('"', ""), source.as_str());
    }
}

/// Source::StaticElf is smaller than Source::Observed.
#[test]
fn test_source_orders_static_elf_before_observed() {
    assert!(Source::StaticElf < Source::Observed);
}
