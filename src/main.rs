use std::env;
use std::path::PathBuf;

use check_schema_json::{run, Error, Options};

fn print_help() {
    eprintln!(
        "\
JSON schema 検証ツール

Usage:
  check_schema_json -s <schema> [--ok] [--max <n>] <file>...

Options:
  -s <schema>   JSON Schema ファイルを指定（必須）
  --ok          検証成功時にも OK 行を出力
  --max <n>     出力するエラー行数の上限
  -h, --help    このヘルプを表示
  /?, /h, /help Windows 風ヘルプエイリアス
"
    );
}

fn main() {
    let mut args = env::args().skip(1);

    let mut schema_path: Option<PathBuf> = None;
    let mut print_ok = false;
    let mut max_errors: Option<usize> = None;
    let mut inputs: Vec<PathBuf> = Vec::new();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-s" => {
                let p = args.next().unwrap_or_else(|| {
                    eprintln!(
                        "-s オプションにはスキーマファイルを指定してください"
                    );
                    std::process::exit(1);
                });
                schema_path = Some(PathBuf::from(p));
            }
            "--ok" => {
                print_ok = true;
            }
            "--max" => {
                let n = args.next().unwrap_or_else(|| {
                    eprintln!("--max オプションには数値を指定してください");
                    std::process::exit(1);
                });
                max_errors = n.parse::<usize>().ok();
                if max_errors.is_none() {
                    eprintln!("--max には整数を指定してください: {n}");
                    std::process::exit(1);
                }
            }
            "-h" | "--help" | "/?" | "/h" | "/help" => {
                print_help();
                return;
            }
            _ if arg.starts_with('-') => {
                eprintln!("未知のオプションです: {arg}");
                print_help();
                std::process::exit(1);
            }
            _ => {
                inputs.push(PathBuf::from(arg));
            }
        }
    }

    let schema_path = schema_path.unwrap_or_else(|| {
        eprintln!("-s <schema> は必須です");
        print_help();
        std::process::exit(1);
    });

    if inputs.is_empty() {
        eprintln!("検証対象の JSON ファイルを 1 つ以上指定してください");
        print_help();
        std::process::exit(1);
    }

    let opts =
        Options { schema_path, input_files: inputs, print_ok, max_errors };

    if let Err(e) = run(opts) {
        eprintln!("{e}");
        match e {
            Error::SchemaCompile(_) => std::process::exit(2),
            _ => std::process::exit(1),
        }
    }
}
