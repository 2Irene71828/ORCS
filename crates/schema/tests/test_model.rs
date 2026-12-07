// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use schema::model::{SCHEMA_VERSION, Source, Specification};

/// Specification::new("prog"): schema_version equals SCHEMA_VERSION, executable is "prog", all four lists are empty.
#[test]
fn test_new_sets_version_and_empty_lists() {
    todo!("write this body from the doc comment above")
}

/// For both variants of Source, as_str() equals the JSON text of that variant with the two quote marks removed (get the JSON text with serde_json::to_string).
#[test]
fn test_source_as_str_matches_json_text() {
    todo!("write this body from the doc comment above")
}

/// Source::StaticElf is smaller than Source::Observed.
#[test]
fn test_source_orders_static_elf_before_observed() {
    todo!("write this body from the doc comment above")
}
