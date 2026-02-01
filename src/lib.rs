//! JSON Schema による JSON 検証 CLI ライブラリ。
//!
//! # コマンド仕様
//!
//! ```text
//! check_schema_json -s <スキーマファイル> [--ok] [--max <最大件数>] <JSONファイル>...
//! ```
//!
//! - `-s <スキーマファイル>`: JSON Schema ファイルを指定（必須）
//! - `<JSONファイル>...`: 検証対象の JSON ファイルを 1 個以上指定
//! - `--ok`: 検証成功時にも `OK: <ファイルパス>` を出力する
//! - `--max <最大件数>`: 出力するエラー行数の上限
//!
//! # 出力仕様
//!
//! 成功（--ok 指定時のみ）
//! ```text
//! OK: <ファイルパス>
//! ```
//!
//! 失敗
//! ```text
//! NG: <ファイルパス>
//!   lack: <JSON Pointer>
//!   undef: <JSON Pointer>
//!   type_miss: <JSON Pointer> should be <期待する型>
//!   too many errors.
//! ```
//!
//! JSON Pointer は RFC 6901 に従う。

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use jsonschema::error::ValidationErrorKind;
use jsonschema::validator_for;
use serde_json::Value;

/// CLI オプション。
#[derive(Debug, Clone)]
pub struct Options {
    pub schema_path: PathBuf,
    pub input_files: Vec<PathBuf>,
    pub print_ok: bool,
    pub max_errors: Option<usize>,
}

/// ライブラリ内で使うエラー型。
#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("failed to read file {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse JSON in {path}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("failed to compile JSON schema: {0}")]
    SchemaCompile(String),
}

fn normalize_path(path: &Path) -> String {
    path.to_string_lossy().replace("\\", "/")
}

/// メイン処理。
pub fn run(opts: Options) -> Result<(), Error> {
    let schema_value = read_json(&opts.schema_path)?;
    let validator = validator_for(&schema_value)
        .map_err(|e| Error::SchemaCompile(e.to_string()))?;

    for path in &opts.input_files {
        let value = match read_json(path) {
            Ok(v) => v,
            Err(e) => {
                println!("NG: {}", normalize_path(path));
                eprintln!("{e}");
                continue;
            }
        };

        let errors = validator.iter_errors(&value);

        let mut printed = 0usize;
        let mut has_error = false;

        for err in errors {
            if !has_error {
                println!("NG: {}", normalize_path(path));
                has_error = true;
            }

            if let Some(max) = opts.max_errors {
                if printed >= max {
                    println!("  too many errors.");
                    break;
                }
            }

            let pointer = format_pointer(err.instance_path().to_string());
            let kind = err.kind();

            match kind {
                ValidationErrorKind::Required { property, .. } => {
                    println!("  lack: {}/{}", pointer, property);
                }
                ValidationErrorKind::Type { kind, .. } => {
                    println!("  type_miss: {} should be {:?}", pointer, kind);
                }
                _ => {
                    println!("  undef: {} ({:?})", pointer, kind);
                }
            }

            printed += 1;
        }

        if !has_error && opts.print_ok {
            println!("OK: {}", normalize_path(path));
        }
    }

    Ok(())
}

fn read_json(path: &Path) -> Result<Value, Error> {
    let mut f = File::open(path).map_err(|e| Error::Io {
        path: path.to_path_buf(),
        source: e,
    })?;
    let mut s = String::new();
    f.read_to_string(&mut s).map_err(|e| Error::Io {
        path: path.to_path_buf(),
        source: e,
    })?;
    let v = serde_json::from_str(&s).map_err(|e| Error::Json {
        path: path.to_path_buf(),
        source: e,
    })?;
    Ok(v)
}

fn format_pointer(raw: String) -> String {
    if raw.is_empty() {
        "/".to_string()
    } else {
        raw
    }
}
