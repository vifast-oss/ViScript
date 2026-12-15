<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# CLIリファレンス

[Tiếng Việt](../cli.md) · [English](../en/cli.md) · **日本語** · [简体中文](../zh/cli.md) · [한국어](../ko/cli.md)

| コマンド | 用途 |
|---|---|
| `vis run <file.vis>` | VMでプログラムを実行（既定。`--interp`でHIRインタプリタ） |
| `vis run -e "<code>"` | 1行プログラムを実行 |
| `vis check <file.vis>` | 実行せず型検査。`VSxxxx`コードを表示 |
| `vis test` | プロジェクトテストを実行（プロジェクトは`tests/`/`test/`、リポジトリ直下は`test/sem`） |
| `vis bench` | `bench fn`マイクロベンチマークを計測 |
| `vis fmt <file.vis>` | 整形結果を標準出力へ（`--write`で上書き、`--check`は検証のみ） |
| `vis repl` | 対話REPL v2（複数行ブロック、式の結果） |
| `vis doc [path\|--std]` | プロジェクト文書を生成（`--format md\|json\|html`、`--out`、`--module`、`--public-only`） |
| `vis explain VS0412` | エラーコードを解説 |
| `vis new <name> [--template bin\|lib\|cli\|http\|etl]` | 新規プロジェクトを作成（`vis.toml`、`src/`、`tests/smoke.vis`） |
| `vis init [--lib\|--bin]` | 現在のディレクトリに`vis.toml` + `.gitignore`を初期化 |
| `vis add` / `remove` / `sync` / `update` | パッケージ管理（`vis.toml` + `vis.lock` v4、`$VIS_HOME/store/pkg`） |
| `vis pkg ...` | パッケージ管理 |
| `vis bundle ...` | 配布バンドルを作成 |
| `vis lsp` | 言語サーバー（VS Code拡張が使用） |
| `vis watch ...` | ファイル変更で再実行 |

## 診断の言語

優先順位順に3つの等価な方法:

1. コマンドラインの`--lang vi|en|ja|zh|ko`
2. 環境変数`VIS_LANG`
3. `vis.toml`の`[diagnostics] lang = "ja"`

無効な値や未指定はベトナム語（`vi`）にフォールバックします。

## ケーパビリティ

プログラムは必要な環境ケーパビリティ（ファイルやネットワークへのアクセスなど）をケーパビリティ・ヘッダで宣言します。
ネイティブ実行では既定で`--strict-caps`により強制され、拒否された操作は`VS0604`と終了コード2で失敗します。
`--grant`は1回の実行に限り特定のケーパビリティを広げます。Webプレイグラウンドはファイル・ネットワーク・プロセス・SQLiteの
ケーパビリティを一切付与しません — その境界はブラウザホストにあるため、解除フラグはありません。

## 終了コード

`0`正常 · `1` `main`からの`Err`または検査コマンド（`check`/`fmt --check`/`test`）失敗 ·
`2`構文／型／権限エラーまたは誤ったコマンド使用 · `3`サンドボックスカーネルを強制できない ·
`4` `--sandbox-check`がLSM状態を読めない · `101`実行時トラップ（`VS05xx`） · `130` REPLでのCtrl-C。
