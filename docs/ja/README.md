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
| 4 | [標準ライブラリ概要](stdlib-overview.md) | 標準ライブラリのモジュール一覧（`v0.50.0` は 665 関数 / 35 モジュール（API 変更なし）、履歴 `v0.49.0` は 665/35、`v0.48.0` は 665/35、`v0.47.0` は 665/35、`v0.46.0` は 665/35、`v0.45.0` は 665/35、`v0.44.0` は 665/35、`v0.43.0` は 665/35、`v0.42.0` は 663/35、`v0.41.0` は 661/35、`v0.40.0` は 657/35、`v0.39.0` は 654/35、`v0.38.0` は 648/35、`v0.37.0` は 643/35、`v0.36.0` は 642/35、`v0.35.0` は 641/35、`v0.34.0` は 640/35、`v0.33.0` は 639/35、`v0.32.0` は 637/35、`v0.31.0` は 635/35、`v0.30.0` は 632/35、`v0.29.0` は 630/35、`v0.28.0` は 627/35、`v0.27.0` は 624/35、`v0.26.0` は 621/35、`v0.25.0` は 618/35、`v0.24.0` は 615/35、`v0.23.0` は 612/35、`v0.22.0` は 610/35、`v0.21.0` は 608/35、`v0.20.0` は 605/35、`v0.19.0` は 603/35、`v0.18.0` は 601/35、`v0.17.0` は 599/35、`v0.16.0` は 597/35、`v0.15.0` は 594/35、`v0.14.0` は 565/34、`v0.13.0` は 502/34、`v0.12.0` は 461/29）。 |
| 5 | [Web ツアー](guide/tour.md) | そのまま実行できる23レッスン（Web ページと共通の原稿）。 |
| 6 | [よくあるエラー](guide/common-errors.md) | 終了コードと頻出エラー（Web ページと共通の原稿）。 |

## 規範参照

- 言語仕様: [`../SPEC.md`](../SPEC.md)
- 字句仕様: [`../SPEC-lex.md`](../SPEC-lex.md)
- 互換性契約: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)

## 注記

- 現在の文書化対象リリース: `v0.50.0`（2026-12-26; interpreter 内部シンボル表の FNV ハッシュ、API/ABI 変更なし・互換性破壊なし; `vis_core::value::Fnv` を使う `FnvMap`/`FnvSet`、`fns`/`lam_params`/`consts`/`const_dang`/`tags`/`sym_ty`/`fn_rets`/`mutable`/`enum_tags`/`rec_ghi` と frame `mutable` を FNV に、VM 不変; リリースバイナリ A/B interp 5 ペア: listbench47 180→168 ms（−6.67%）、opt-bench 32→31 ms（−3.12%）、mapbench 28→27 ms（−3.57%）、showbench46 はノイズ内; `API-STD = 665/35` 不変; 履歴 `v0.49.0 = 665/35` interpreter ホットパス、`v0.48.0 = 665/35` 無効予算 fast-path、`v0.47.0 = 665/35` `EnvMap` FNV; `vis migrate` なし）。
- `0.49` → `v0.50.0` アップグレードガイド（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.49-len-0.50.md`](../vi/nang-cap-0.49-len-0.50.md)。前版 `0.48` → `v0.49.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.48-len-0.49.md`](../vi/nang-cap-0.48-len-0.49.md)。前版 `0.47` → `v0.48.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.47-len-0.48.md`](../vi/nang-cap-0.47-len-0.48.md)。前版 `0.46` → `v0.47.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.46-len-0.47.md`](../vi/nang-cap-0.46-len-0.47.md)。前版 `0.45` → `v0.46.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.45-len-0.46.md`](../vi/nang-cap-0.45-len-0.46.md)。前版 `0.44` → `v0.45.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.44-len-0.45.md`](../vi/nang-cap-0.44-len-0.45.md)。前版 `0.43` → `v0.44.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.43-len-0.44.md`](../vi/nang-cap-0.43-len-0.44.md)。前版 `0.42` → `v0.43.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.42-len-0.43.md`](../vi/nang-cap-0.42-len-0.43.md)。前版 `0.41` → `v0.42.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.41-len-0.42.md`](../vi/nang-cap-0.41-len-0.42.md)。前版 `0.40` → `v0.41.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.40-len-0.41.md`](../vi/nang-cap-0.40-len-0.41.md)。前版 `0.39` → `v0.40.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.39-len-0.40.md`](../vi/nang-cap-0.39-len-0.40.md)。前版 `0.38` → `v0.39.0`（2026-12-25、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.38-len-0.39.md`](../vi/nang-cap-0.38-len-0.39.md)。前版 `0.37` → `v0.38.0`（2026-12-25、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.37-len-0.38.md`](../vi/nang-cap-0.37-len-0.38.md)。前版 `0.36` → `v0.37.0`（2026-12-25、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.36-len-0.37.md`](../vi/nang-cap-0.36-len-0.37.md)。前版 `0.35` → `v0.36.0`（2026-12-25、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.35-len-0.36.md`](../vi/nang-cap-0.35-len-0.36.md)。前版 `0.34` → `v0.35.0`（2026-12-25、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.34-len-0.35.md`](../vi/nang-cap-0.34-len-0.35.md)。前版 `0.33` → `v0.34.0`（2026-12-25、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.33-len-0.34.md`](../vi/nang-cap-0.33-len-0.34.md)。前版 `0.32` → `v0.33.0`: [`../vi/nang-cap-0.32-len-0.33.md`](../vi/nang-cap-0.32-len-0.33.md)。`0.31` → `v0.32.0`: [`../vi/nang-cap-0.31-len-0.32.md`](../vi/nang-cap-0.31-len-0.32.md)。`0.30` → `v0.31.0`: [`../vi/nang-cap-0.30-len-0.31.md`](../vi/nang-cap-0.30-len-0.31.md)。`0.29` → `v0.30.0`: [`../vi/nang-cap-0.29-len-0.30.md`](../vi/nang-cap-0.29-len-0.30.md)。`0.28` → `v0.29.0`: [`../vi/nang-cap-0.28-len-0.29.md`](../vi/nang-cap-0.28-len-0.29.md)。`0.27` → `v0.28.0`: [`../vi/nang-cap-0.27-len-0.28.md`](../vi/nang-cap-0.27-len-0.28.md)。`0.26` → `v0.27.0`: [`../vi/nang-cap-0.26-len-0.27.md`](../vi/nang-cap-0.26-len-0.27.md)。`0.25` → `v0.26.0`: [`../vi/nang-cap-0.25-len-0.26.md`](../vi/nang-cap-0.25-len-0.26.md)。`0.24` → `v0.25.0`: [`../vi/nang-cap-0.24-len-0.25.md`](../vi/nang-cap-0.24-len-0.25.md)。`0.23` → `v0.24.0`: [`../vi/nang-cap-0.23-len-0.24.md`](../vi/nang-cap-0.23-len-0.24.md)。`0.22` → `v0.23.0`: [`../vi/nang-cap-0.22-len-0.23.md`](../vi/nang-cap-0.22-len-0.23.md)。`0.21` → `v0.22.0`: [`../vi/nang-cap-0.21-len-0.22.md`](../vi/nang-cap-0.21-len-0.22.md)。`0.20` → `v0.21.0`: [`../vi/nang-cap-0.20-len-0.21.md`](../vi/nang-cap-0.20-len-0.21.md)。`0.19` → `v0.20.0`: [`../vi/nang-cap-0.19-len-0.20.md`](../vi/nang-cap-0.19-len-0.20.md)。`0.18` → `v0.19.0`: [`../vi/nang-cap-0.18-len-0.19.md`](../vi/nang-cap-0.18-len-0.19.md)。`0.17` → `v0.18.0`: [`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md)。履歴 `0.16` → `v0.17.0`: [`../vi/nang-cap-0.16-len-0.17.md`](../vi/nang-cap-0.16-len-0.17.md)。履歴 `0.15` → `v0.16.0`: [`../vi/nang-cap-0.15-len-0.16.md`](../vi/nang-cap-0.15-len-0.16.md)。履歴 `0.14` → `v0.15.0`: [`../vi/nang-cap-0.14-len-0.15.md`](../vi/nang-cap-0.14-len-0.15.md)。履歴 `0.13` → `v0.14.0`: [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md)。
- [ブラウザ Playground](https://viscript.vifast.org/ja/playground) では、ローカルインストールなしで ViScript を WebAssembly 上で実行できる。
- 完全な文書一覧（ベトナム語版が正本）は [`../README.md`](../README.md) を参照。
