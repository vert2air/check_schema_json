# check_schema_json  
**Validate JSON files against a JSON Schema from the command line**

`check_schema_json` は、JSON Schema に基づいて JSON ファイルを検証するための高速でシンプルな CLI ツールです。  
スキーマの必須項目チェック、型チェック、エラーの最大件数制限、RFC 6901 に準拠した JSON Pointer 表示など、実用的な機能を備えています。

---

## Features

- Validate JSON files using a JSON Schema  
- Clear and stable CLI output  
- RFC 6901 JSON Pointer support  
- Limit the number of reported errors (`--max`)  
- Print OK results (`--ok`)  
- Cross‑platform, OS 非依存のパス表記（常に `/`）  
- Rust 製の高速バリデータ（`jsonschema` crate v0.40 系）

---

## Installation

```bash
cargo install check_schema_json
```

または、リポジトリを clone してビルド：

```bash
cargo build --release
```

---

## Usage

```
check_schema_json -s <schema.json> [--ok] [--max <N>] <file1.json> <file2.json> ...
```

### Options

| Option | Description |
|--------|-------------|
| `-s <schema>` | JSON Schema ファイル（必須） |
| `--ok` | 検証成功時にも `OK:` を表示 |
| `--max <N>` | エラー出力の最大件数 |
| `-h`, `--help` | ヘルプ表示 |

---

## Examples

### OK 出力を表示する

```bash
check_schema_json -s schema.json --ok data.json
```

出力：

```
OK: data.json
```

### 型エラーの例

```bash
check_schema_json -s schema.json data_invalid.json
```

出力：

```
NG: data_invalid.json
  type_miss: /age should be integer
```

### エラー件数を制限する

```bash
check_schema_json -s schema_many.json --max 1 ng_many.json
```

出力：

```
NG: ng_many.json
  type_miss: /age should be integer
  too many errors.
```

---

## JSON Pointer

エラー位置は RFC 6901 に準拠した JSON Pointer で表示されます。

例：

```
/user/profile/age
```

---

## Testing

本プロジェクトは以下の 2 種類のテストを備えています：

- **cargo test**  
  - CLI の振る舞いテスト（assert_cmd）  
  - プロパティテスト（proptest）  
- **tests/data/**  
  - CLI テスト用の JSON / Schema データセット

テスト実行：

```bash
cargo test
```

---

## Project Structure

```
check_schema_json/
├─ src/
│  ├─ main.rs
│  └─ lib.rs
├─ tests/
│  ├─ cli_argo_equiv.rs
│  ├─ cli_smoke.rs
│  └─ prop_validation.rs
├─ tests/data/
│  ├─ schema_*.json
│  └─ *.json
└─ LICENSE
```

---

## License

This project is licensed under the **MIT License**.  
詳細は LICENSE ファイルを参照してください。

---

## Contributing

Pull Request / Issue は歓迎します。  
