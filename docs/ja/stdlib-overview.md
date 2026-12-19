<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 標準ライブラリ概要

[Tiếng Việt](../README.md) · [English](../en/stdlib-overview.md) · **日本語** · [简体中文](../zh/stdlib-overview.md) · [한국어](../ko/stdlib-overview.md)

`main`（`v0.12.0`）における（`v0.12.0` はアーキテクチャ／エラーモデル／文書のみで API 不変）：標準ライブラリ API は **31 モジュール 469 関数**である（`std/text` — Unicode 正規化/casefold/書記素/語数、`std/compress` — gzip/zlib・展開上限 64 MiB を含む）。`v0.7.0` は 457 関数/29 モジュールで公開 API を凍結し、`v0.8.0` では `proc.spawn_with`、`bytes.get`、`list.get_or`、`base64.encode_bytes`、`base64.decode_bytes` を追加し、`path.is_abs` を削除した（`path.is_absolute` を使用）。完全なシグネチャ一覧はリポジトリの `agent/API-STD.txt` に生成され、Web の[リファレンスページ](https://viscript.vifast.org/ja/guide/reference)でフィルタ付きで参照できる。

モジュールは`std/...`名前空間にまとめられます：引数、コレクション、文字列、数値、時間、IO、ファイルシステム、
ネットワーク、プロセス、SQLite、JSON/TOML、正規表現、暗号ヘルパーなど。失敗しうる関数は`Result[T, Error]`を返します。

## 組み込みメソッド

`Option`と`Result`は23メソッドのコア（`map`、`and_then`、`unwrap_or`、`ok_or`、`context`…）を共有し、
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
