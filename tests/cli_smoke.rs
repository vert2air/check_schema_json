use assert_cmd::Command;
use predicates::str::contains;
use std::fs;
use std::path::PathBuf;

fn write_temp(dir: &PathBuf, name: &str, content: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, content).unwrap();
    path
}

#[test]
fn cli_prints_ok_with_ok_flag() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().to_path_buf();

    let schema = r#"
    {
      "type": "object",
      "properties": { "age": { "type": "integer" } },
      "required": ["age"]
    }
    "#;
    let schema_path = write_temp(&dir, "schema.json", schema);

    let json_ok = r#"{ "age": 42 }"#;
    let json_path = write_temp(&dir, "ok.json", json_ok);

    Command::cargo_bin("check_schema_json")
        .unwrap()
        .arg("-s")
        .arg(&schema_path)
        .arg("--ok")
        .arg(&json_path)
        .assert()
        .success()
        .stdout(contains("OK:"));
}
