<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 標準ライブラリ概要

[Tiếng Việt](../README.md) · [English](../en/stdlib-overview.md) · **日本語** · [简体中文](../zh/stdlib-overview.md) · [한국어](../ko/stdlib-overview.md)

`main`（公開リリースは `v0.12.0`、未リリースの `0.13.0` を開発中）：公開済み `v0.12.0` の API は **29 モジュール 461 関数**であり、現在の `main` は **31 モジュール 469 関数**である。`v0.7.0` は 457 関数/29 モジュールで公開 API を凍結し、`v0.8.0` では `proc.spawn_with`、`bytes.get`、`list.get_or`、`base64.encode_bytes`、`base64.decode_bytes` を追加し、`path.is_abs` を削除した（`path.is_absolute` を使用）。完全なシグネチャ一覧はリポジトリの `agent/API-STD.txt` に生成され、Web の[リファレンスページ](https://viscript.vifast.org/ja/guide/reference)でフィルタ付きで参照できる。

## `main` の新規追加（0.13.0 開発中・未リリース）

- **`std/text`**（4 関数）：`text.normalize(s, form)` は完全な Unicode 正規化（NFC/NFD/NFKC/NFKD、不正な形式は `Err(Error)`）、`text.casefold(s)` は完全な Unicode CaseFolding の**近似**（Unicode の小文字化に `ß`/`ẞ` → `ss`、`ς` → `σ` を加える。`ﬁ`/`ﬀ` などの合字や稀な互換クラスは統合しない）、`text.graphemes(s)` は UAX #29 の**近似**分割（結合文字、異体字セレクタ、絵文字修飾子/タグ、ZWJ、地域指示子フラグ対、CRLF。Hangul jamo、Indic conjunct の並べ替え、特殊な keycap、GB9c などは標準より多くのクラスタに分割され得る既知の制限あり）、`text.word_count(s)` は形態論辞書や単語分割規則を使わず Unicode 空白区切りの語数を数える。
- **`std/compress`**（4 関数）：`compress.gzip_encode`/`gzip_decode`（RFC 1952、復号は `MultiGzDecoder` で連結された複数 gzip メンバーを受け付ける）と `compress.zlib_encode`/`zlib_decode`（RFC 1950）が `bytes` を扱う。展開出力は zip 爆弾対策として **64 MiB**（`COMPRESS_MAX_OUTPUT_BYTES`）に制限され、破損データまたは上限超過は panic せず `Err(Error)` を返す。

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
