<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript ドキュメント（日本語）

[Tiếng Việt](../README.md) · [English](../en/README.md) · **日本語** · [简体中文](../zh/README.md) · [한국어](../ko/README.md)

## 対象範囲

本ページは ViScript ドキュメントへの日本語の入口（索引）である。入門的な案内であり、規範仕様そのものではない。

## 推奨される読書順

| 手順 | 文書 | 目的 |
|---|---|---|
| 1 | [はじめに](guide/getting-started.md) | インストール、最初のプログラム、CLI 終了コードの規約。 |
| 2 | [構文ツアー](tour.md) | 型、`Option`/`Result`、`enum`/`match`、trait、並行処理などの中核概念。 |
| 3 | [CLI リファレンス](cli.md) | コマンド体系と主要フラグ。 |
| 4 | [標準ライブラリ概要](stdlib-overview.md) | 標準ライブラリのモジュール一覧（`v0.14.0` は 565 関数 / 34 モジュール、履歴 `v0.13.0` は 502/34、`v0.12.0` は 461/29）。 |
| 5 | [Web ツアー](guide/tour.md) | そのまま実行できる23レッスン（Web ページと共通の原稿）。 |
| 6 | [よくあるエラー](guide/common-errors.md) | 終了コードと頻出エラー（Web ページと共通の原稿）。 |

## 規範参照

- 言語仕様: [`../SPEC.md`](../SPEC.md)
- 字句仕様: [`../SPEC-lex.md`](../SPEC-lex.md)
- 互換性契約: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)

## 注記

- 現在の文書化対象リリース: `v0.14.0`（2026-12-19; 追加型・互換性破壊なし; 一級の時刻型 `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime`、63 の `std/time` 関数追加、`API-STD = 565/34`、DST gap/fold ポリシー、IANA tzdb + ネイティブ向け 33 ゾーン内蔵フォールバック、TOML local date/time/local date-time。履歴 `v0.13.0 = 502/34` は実体の `ref[T]`/`weak[T]`、`defer`、プラグイン ABI v3、`cap[Env]`/`cap[Term]` 強制、`vis lint`/JUnit/SARIF/snapshot/profile、REPL/LSP auto-import、遅延 stream、derives、IANA/DST など; `v0.12.0 = 461/29`）。日本語版は `docs/ja/`、英語版は `docs/en/`、ベトナム語正本は `docs/README.md` にあります。詳細は [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md)。
- `0.13` → `v0.14.0` アップグレードガイド（2026-12-19 リリース、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md)。履歴 `0.12` → `v0.13.0`: [`../vi/nang-cap-0.12-len-0.13.md`](../vi/nang-cap-0.12-len-0.13.md)。
- [ブラウザ Playground](https://viscript.vifast.org/ja/playground) では、ローカルインストールなしで ViScript を WebAssembly 上で実行できる。
- 完全な文書一覧（ベトナム語版が正本）は [`../README.md`](../README.md) を参照。
