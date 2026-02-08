use std::fs;
use std::path::{Path, PathBuf};

use check_schema_json::{run, Options};
use proptest::prelude::*;
use serde_json::json;

fn write_temp_json(
    dir: &Path,
    name: &str,
    value: &serde_json::Value,
) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, value.to_string()).unwrap();
    path
}

proptest! {
    #[test]
    fn integer_schema_accepts_all_integers(v in any::<i64>()) {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().to_path_buf();

        // { "type": "integer" } という単純なスキーマ
        let schema_path = dir.join("schema.json");
        fs::write(&schema_path, r#"{ "type": "integer" }"#).unwrap();

        let value = json!(v);
        let file_path = write_temp_json(&dir, "value.json", &value);

        let opts = Options {
            schema_path: schema_path.clone(),
            input_files: vec![file_path],
            print_ok: false,
            max_errors: Some(10),
        };

        // 整数なら必ず OK になることを期待
        run(opts).unwrap();
    }
}
