use schema::io::specification_schema_json;
use test_support::{test_assert_text_matches_file, test_repo_root};

/// The generated schema text equals schemas/specification.schema.json.
#[test]
fn test_committed_schema_matches_rust_types() {
    let generated = specification_schema_json().unwrap();
    let committed_path = test_repo_root()
        .join("schemas")
        .join("specification.schema.json");
    test_assert_text_matches_file(&generated, &committed_path);
}

/// Run on purpose, once after every change to the types:
/// 'cargo test -p schema --test test_schema_file -- --ignored'
#[test]
#[ignore = "rewrites schemas/specification.schema.json; run on purpose"]
fn test_regenerate_schema_file() {
    let generated = specification_schema_json().unwrap();
    let schemas_dir = test_repo_root().join("schemas");
    std::fs::create_dir_all(&schemas_dir).unwrap();
    std::fs::write(schemas_dir.join("specification.schema.json"), generated).unwrap();
}
