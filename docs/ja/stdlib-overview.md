<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 標準ライブラリ概要

[Tiếng Việt](../thu-vien-chuan.md) · [English](../en/stdlib-overview.md) · **日本語** · [简体中文](../zh/stdlib-overview.md) · [한국어](../ko/stdlib-overview.md)

`main`（`v0.8.0`）は**29モジュール461関数**です（`v0.7.0` は457で凍結。0.8.0 で `proc.spawn_with` と4関数を追加、`path.is_abs` を削除）。リリース`v0.7.0`では**29モジュール457関数**に固定されました（`std/bit`・`std/term` を追加、`fs.read_raw`/`write_raw`、`proc.run_out`/`run_with_out` + `ProcOut`、ストリーミングI/O、Windows CSPRNG を含む。前リリース`v0.6.0`は27モジュール420関数）。完全なシグネチャ一覧は
リポジトリの`agent/API-STD.txt`に生成され、Webの[リファレンスページ](https://viscript.vifast.org/ja/guide/reference)が
フィルター付きで表示します。

モジュールは`std.*`名前空間をグループ化します：引数、コレクション、文字列、数値、時間、IO、ファイルシステム、
ネットワーク、プロセス、SQLite、JSON/TOML、正規表現、暗号ヘルパーなど。失敗しうる関数は`Result[T, Error]`を返します。

## 組み込みメソッド

`Option`と`Result`は20メソッドのコア（`map`、`and_then`、`unwrap_or`、`ok_or`、`context`…）を共有し、
欠如と失敗を`null`や例外なしに合成できます。リスト、文字列、map、set、ストリーム、bytesには固有の
組み込みメソッドがあります:

```vis
let xs = [1, 2, 3, 4]
print(xs.map(x => x * x).filter(x => x > 5).sum())
print("  hello  ".trim().upper())
```

```vis
let name: str? = Some("An")
print(name.unwrap_or("友達"))
```

## 入力の読み取り

```vis
use std/io

io.eprint("お名前は？ ")
let name = match io.read_line():
    Ok(s): s.trim()
    Err(e): "友達"
print("こんにちは、{name}！")
```

Webではプレイグラウンドの入力欄に入力します。各行が`io.read_line()`呼び出しに1回答えます。
