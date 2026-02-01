use assert_cmd::Command;
use predicates::str::contains;
use std::path::PathBuf;

fn data(name: &str) -> PathBuf {
    PathBuf::from("tests/data").join(name)
}

#[test]
fn argo_ok_output() {
    Command::cargo_bin("check_schema_json")
        .unwrap()
        .args([
            "-s",
            data("schema_object_age.json").to_str().unwrap(),
            "--ok",
            data("ok_age.json").to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(contains("OK: tests/data/ok_age.json"));
}

#[test]
fn argo_type_miss() {
    Command::cargo_bin("check_schema_json")
        .unwrap()
        .args([
            "-s",
            data("schema_object_age.json").to_str().unwrap(),
            data("ng_age_type.json").to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(contains("NG: tests/data/ng_age_type.json"))
        .stdout(contains("type_miss: /age"));
}

#[test]
fn argo_max_errors() {
    Command::cargo_bin("check_schema_json")
        .unwrap()
        .args([
            "-s",
            data("schema_many.json").to_str().unwrap(),
            "--max",
            "1",
            data("ng_many.json").to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(contains("NG: tests/data/ng_many.json"))
        .stdout(contains("too many errors."));
}
