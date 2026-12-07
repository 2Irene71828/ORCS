// SKELETON: remove the next line when this file is finished.
#![allow(unused_variables, unused_imports, dead_code)]

use schema::io::specification_schema_json;
use test_support::{test_assert_text_matches_file, test_repo_root};

/// The generated schema text equals schemas/specification.schema.json.
#[test]
fn test_committed_schema_matches_rust_types() {
    todo!("write this body from the doc comment above")
}

/// Run on purpose, once after every change to the types:
/// 'cargo test -p schema --test test_schema_file -- --ignored'
#[test]
#[ignore = "rewrites schemas/specification.schema.json; run on purpose"]
fn test_regenerate_schema_file() {
    todo!("write this body from the doc comment above")
}
