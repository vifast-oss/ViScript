<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript ドキュメント（日本語）

[Tiếng Việt](../vi/README.md) · [English](../README.md) · **日本語** · [简体中文](../zh/README.md) · [한국어](../ko/README.md)

## 対象範囲

本ページは ViScript ドキュメントへの日本語の入口（索引）である。入門的な案内であり、規範仕様そのものではない。

## 推奨される読書順

| 手順 | 文書 | 目的 |
|---|---|---|
| 1 | [はじめに](getting-started.md) | インストール、最初のプログラム、CLI 終了コードの規約。 |
| 2 | [構文ツアー](tour.md) | 型、`Option`/`Result`、`enum`/`match`、trait、並行処理などの中核概念。 |
| 3 | [CLI リファレンス](cli.md) | コマンド体系と主要フラグ。 |
| 4 | [標準ライブラリ概要](stdlib-overview.md) | 標準ライブラリのモジュール一覧（`v0.11.0`、461 関数 / 29 モジュール）。 |

## 規範参照

- 言語仕様: [`../SPEC.md`](../SPEC.md)
- 字句仕様: [`../SPEC-lex.md`](../SPEC-lex.md)
- 互換性契約: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)

## 注記

- 現在の文書化対象リリース: `v0.11.0`（2026-12-18; 文書の英語優先化・Web アーキテクチャ最適化・重複削除、`API-STD = 461/29` は不変）。英語が一次文書で、日本語版は `docs/ja/`、ベトナム語版は `docs/vi/` にあります。詳細は [`../nang-cap-0.10-len-0.11.md`](../nang-cap-0.10-len-0.11.md) と [`../nang-cap-0.9-len-0.10.md`](../nang-cap-0.9-len-0.10.md) を参照。
- [ブラウザ Playground](https://viscript.vifast.org/ja/playground) では、ローカルインストールなしで ViScript を WebAssembly 上で実行できる。
- 完全な文書一覧（英語版が一次）は [`../README.md`](../README.md)、ベトナム語版は [`../vi/README.md`](../vi/README.md) を参照。
