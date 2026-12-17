<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript ドキュメント（日本語）

[Tiếng Việt](../README.md) · [English](../en/README.md) · **日本語** · [简体中文](../zh/README.md) · [한국어](../ko/README.md)

## 対象範囲

本ページは ViScript ドキュメントへの日本語の入口（索引）である。入門的な案内であり、規範仕様そのものではない。

## 推奨される読書順

| 手順 | 文書 | 目的 |
|---|---|---|
| 1 | [はじめに](getting-started.md) | インストール、最初のプログラム、CLI 終了コードの規約。 |
| 2 | [構文ツアー](tour.md) | 型、`Option`/`Result`、`enum`/`match`、trait、並行処理などの中核概念。 |
| 3 | [CLI リファレンス](cli.md) | コマンド体系と主要フラグ。 |
| 4 | [標準ライブラリ概要](stdlib-overview.md) | 標準ライブラリのモジュール一覧（`v0.9.0`、461 関数 / 29 モジュール）。 |

## 規範参照

- 言語仕様: [`../SPEC.md`](../SPEC.md)
- 字句仕様: [`../SPEC-lex.md`](../SPEC-lex.md)
- 互換性契約: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)

## 注記

- 現在の文書化対象リリース: `v0.9.0`（2026-12-18; アーキテクチャ／公開面の凍結、`API-STD = 461/29` は不変）。`v0.8.0`（2026-12-17）は `v0.7.0` の 457 / 29 凍結後に 461 / 29 を提供した。詳細は [`../nang-cap-0.8-len-0.9.md`](../nang-cap-0.8-len-0.9.md)。
- [ブラウザ Playground](https://viscript.vifast.org/ja/playground) では、ローカルインストールなしで ViScript を WebAssembly 上で実行できる。
- 完全な文書一覧（ベトナム語版が基準）は [`../README.md`](../README.md) を参照。
