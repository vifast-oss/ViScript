<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScriptドキュメント（日本語）

[ベトナム語ドキュメント](../README.md) · [English](../en/README.md) · **日本語** · [简体中文](../zh/README.md) · [한국어](../ko/README.md)

初めての方はこの順序で：

| 手順 | ドキュメント | 内容 |
|---|---|---|
| 1 | [はじめに](getting-started.md) | `visup`でインストール、最初のプログラム、終了コード表 |
| 2 | [構文ツアー](tour.md) | 変数、型、単位、`Option`/`Result`、`enum`/`match`、trait、並行処理 |
| 3 | [CLIリファレンス](cli.md) | 全`vis`コマンドと`--lang`／ケーパビリティフラグ |
| 4 | [標準ライブラリ概要](stdlib-overview.md) | 29モジュール／461関数の地図（`v0.8.0`、v0.7.0 は457） |

インストールなしでブラウザでも試せます。[プレイグラウンド](https://viscript.vifast.org/ja/playground)は
同じ言語をWebAssemblyで実行し、日本語の診断を表示します。

規範的な仕様は[`../SPEC.md`](../SPEC.md)（および字句仕様[`../SPEC-lex.md`](../SPEC-lex.md)）です。
これらのガイドは入門であり仕様ではありません。リリース`v0.7.0`で公開標準ライブラリAPIは
`v0.7.0` リリースでは29モジュール457関数に固定されました（前リリース`v0.6.0`は27モジュール420関数）。現行公開版 `v0.8.0`（2026-12-17）は 461 関数（`API-STD = 461`、29モジュール）です。
