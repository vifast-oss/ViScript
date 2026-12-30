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
| 4 | [標準ライブラリ概要](stdlib-overview.md) | 標準ライブラリのモジュール一覧（`v0.56.0` は 665 関数 / 35 モジュール（API 変更なし）、履歴 `v0.55.0` は 665/35、`v0.51.0` は 665/35、`v0.49.0` は 665/35、`v0.48.0` は 665/35、`v0.47.0` は 665/35、`v0.46.0` は 665/35、`v0.45.0` は 665/35、`v0.44.0` は 665/35、`v0.43.0` は 665/35、`v0.42.0` は 663/35、`v0.41.0` は 661/35、`v0.40.0` は 657/35、`v0.39.0` は 654/35、`v0.38.0` は 648/35、`v0.37.0` は 643/35、`v0.36.0` は 642/35、`v0.35.0` は 641/35、`v0.34.0` は 640/35、`v0.33.0` は 639/35、`v0.32.0` は 637/35、`v0.31.0` は 635/35、`v0.30.0` は 632/35、`v0.29.0` は 630/35、`v0.28.0` は 627/35、`v0.27.0` は 624/35、`v0.26.0` は 621/35、`v0.25.0` は 618/35、`v0.24.0` は 615/35、`v0.23.0` は 612/35、`v0.22.0` は 610/35、`v0.21.0` は 608/35、`v0.20.0` は 605/35、`v0.19.0` は 603/35、`v0.18.0` は 601/35、`v0.17.0` は 599/35、`v0.16.0` は 597/35、`v0.15.0` は 594/35、`v0.14.0` は 565/34、`v0.13.0` は 502/34、`v0.12.0` は 461/29）。 |
| 5 | [Web ツアー](guide/tour.md) | そのまま実行できる23レッスン（Web ページと共通の原稿）。 |
| 6 | [よくあるエラー](guide/common-errors.md) | 終了コードと頻出エラー（Web ページと共通の原稿）。 |

## 規範参照

- 言語仕様: [`../SPEC.md`](../SPEC.md)
- 字句仕様: [`../SPEC-lex.md`](../SPEC-lex.md)
- 互換性契約: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)

## 注記

- 現在の文書化対象リリース: `v0.91.0`（2026-12-30; 大型機能リリース：`std/decimal` 16 個の正確な小数関数、バイナリ HTTP multipart `parse_multipart_bytes`/`multipart_encode`、リダイレクト追従 GET bytes `get_resp_bytes_redirect*`、`break`/`continue` のループラベル；追加型・互換性破壊なし；`API-STD = 685/36`；`vis migrate` なし）。
- `0.90` → `v0.91.0` アップグレードガイド（リリース済み 2026-12-30、ベトナム語、`std/decimal`、バイナリ multipart、リダイレクト追従 GET bytes、ループラベル、`API-STD 685/36` 不変、`vis migrate` なし）: [`../vi/nang-cap-0.90-tinh-nang-0.91.md`](../vi/nang-cap-0.90-tinh-nang-0.91.md)。
- `0.89` → `v0.91.0` アップグレードガイド（リリース済み 2026-12-26、ベトナム語、`bytes` の `eq_ignore_ascii_case`/`strip_*`/`remove_*`/`to_ascii_*` 高速経路の拡張、`API-STD 665/35` 不変、`vis migrate` なし）: [`../vi/nang-cap-0.89-baffix-0.90.md`](../vi/nang-cap-0.89-baffix-0.90.md)。
- `0.88` → `v0.89.0` アップグレードガイド（前版 2026-12-26、ベトナム語、2 引数 `str.replace`/`replace_first`/`replace_last` 高速経路、`API-STD 665/35` 不変、`vis migrate` なし）: [`../vi/nang-cap-0.88-replace-0.89.md`](../vi/nang-cap-0.88-replace-0.89.md)。
- `0.87` → `v0.88.0` アップグレードガイド（前版 2026-12-26、ベトナム語、引数なし `map.keys`/`values`、`list.reverse`、`bytes.hex`/`list`/`reverse` 高速経路、`API-STD 665/35` 不変、`vis migrate` なし）: [`../vi/nang-cap-0.87-coll-0.88.md`](../vi/nang-cap-0.87-coll-0.88.md)。
- `0.86` → `v0.87.0` アップグレードガイド（前版 2026-12-26、ベトナム語、`str` 高速経路の集約と `split`/`trim_matches`/`lines`/`split_whitespace`、`API-STD 665/35` 不変、`vis migrate` なし）: [`../vi/nang-cap-0.86-misc-0.87.md`](../vi/nang-cap-0.86-misc-0.87.md)。
- `0.85` → `v0.86.0` アップグレードガイド（前版 2026-12-26、ベトナム語、`str` の `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches` 高速経路の拡張、`API-STD 665/35` 不変、`vis migrate` なし）: [`../vi/nang-cap-0.85-split-0.86.md`](../vi/nang-cap-0.85-split-0.86.md)。
- `0.84` → `v0.85.0` アップグレードガイド（前版 2026-12-26、ベトナム語、単一引数 `str` の `find`/`rfind`/`count`/`strip_prefix`/`strip_suffix` 高速経路の拡張、`API-STD 665/35` 不変、`vis migrate` なし）: [`../vi/nang-cap-0.84-str-0.85.md`](../vi/nang-cap-0.84-str-0.85.md)。
- `0.83` → `v0.84.0` アップグレードガイド（前版 2026-12-26、ベトナム語、単一引数 `list`/`map`/`bytes` 参照の高速経路、`API-STD 665/35` 不変、`vis migrate` なし）: [`../vi/nang-cap-0.83-lookup-0.84.md`](../vi/nang-cap-0.83-lookup-0.84.md)。
- `0.81` → `v0.83.0` アップグレードガイド（前版 2026-12-26、ベトナム語、`bytes.index_of`/`count` 高速経路の拡張、`vis migrate` なし）: [`../vi/nang-cap-0.82-bidx-0.83.md`](../vi/nang-cap-0.82-bidx-0.83.md)。
- `0.81` → `v0.82.0` アップグレードガイド（前版 2026-12-26、ベトナム語、単一引数 `bytes` 述語群の高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.81-bytes-0.82.md`](../vi/nang-cap-0.81-bytes-0.82.md)。
- `0.79` → `v0.81.0` アップグレードガイド（前版 2026-12-26、ベトナム語、引数なし `str.parse_int`/`str.parse_float`/`str.parse_bool` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.80-parse-0.81.md`](../vi/nang-cap-0.80-parse-0.81.md)。
- `0.79` → `v0.80.0` アップグレードガイド（前版 2026-12-26、ベトナム語、引数なし `str.byte_len`/`str.char_count`/`str.reverse` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.79-meta-0.80.md`](../vi/nang-cap-0.79-meta-0.80.md)。
- `0.78` → `v0.79.0` アップグレードガイド（前版 2026-12-26、ベトナム語、引数なし `str.upper`/`str.lower` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.78-upper-0.79.md`](../vi/nang-cap-0.78-upper-0.79.md)。
- `0.77` → `v0.78.0` アップグレードガイド（前版 2026-12-26、ベトナム語、引数なし `str.trim`/`trim_start`/`trim_end` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.77-trim-0.78.md`](../vi/nang-cap-0.77-trim-0.78.md)。
- `0.76` → `v0.77.0` アップグレードガイド（前版 2026-12-26、ベトナム語、引数なし `str` 述語群の高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.76-pred-0.77.md`](../vi/nang-cap-0.76-pred-0.77.md)。
- `0.75` → `v0.76.0` アップグレードガイド（前版 2026-12-26、ベトナム語、引数なし `str.is_ascii()` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.75-isascii-0.76.md`](../vi/nang-cap-0.75-isascii-0.76.md)。
- `0.74` → `v0.75.0` アップグレードガイド（前版 2026-12-26、ベトナム語、単一引数 `str.starts_with`/`ends_with` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.74-prefix-0.75.md`](../vi/nang-cap-0.74-prefix-0.75.md)。
- `0.73` → `v0.74.0` アップグレードガイド（前版 2026-12-26、ベトナム語、単一引数 `str.contains(sub)` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.73-contains-0.74.md`](../vi/nang-cap-0.73-contains-0.74.md)。
- `0.72` → `v0.73.0` アップグレードガイド（前版 2026-12-26、ベトナム語、`StdId::from_name` による `sig_of(std/*)` O(1) 検索、`vis migrate` なし）: [`../vi/nang-cap-0.72-std-lookup-0.73.md`](../vi/nang-cap-0.72-std-lookup-0.73.md)。
- `0.71` → `v0.72.0` アップグレードガイド（前版 2026-12-26、ベトナム語、単一引数 `set.add(v)`/`set.remove(v)` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.71-set-add-0.72.md`](../vi/nang-cap-0.71-set-add-0.72.md)。
- `0.70` → `v0.71.0` アップグレードガイド（前版 2026-12-26、ベトナム語、単一引数 `list.push(v)` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.70-push-0.71.md`](../vi/nang-cap-0.70-push-0.71.md)。
- `0.69` → `v0.70.0` アップグレードガイド（前版 2026-12-26、ベトナム語、`call_hfn_than` の一時 `Vec` プール、`vis migrate` なし）: [`../vi/nang-cap-0.69-pool-0.70.md`](../vi/nang-cap-0.69-pool-0.70.md)。
- `0.68` → `v0.69.0` アップグレードガイド（リリース済み 2026-12-26、ベトナム語、単一引数 `set.union/intersect/diff` + `set` helper 共通化、`vis migrate` なし）: [`../vi/nang-cap-0.68-set-0.69.md`](../vi/nang-cap-0.68-set-0.69.md)。
- `0.66` → `v0.68.0` アップグレードガイド（リリース済み 2026-12-26、ベトナム語、単一引数 `set.has(k)` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.67-len-0.68.md`](../vi/nang-cap-0.67-len-0.68.md)。
- `0.66` → `v0.67.0` アップグレードガイド（リリース済み 2026-12-26、ベトナム語、引数なし `.is_empty()` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.66-len-0.67.md`](../vi/nang-cap-0.66-len-0.67.md)。
- `0.65` → `v0.66.0` アップグレードガイド（リリース済み 2026-12-26、ベトナム語、ASCII 文字列 `.len()` 高速化、`vis migrate` なし）: [`../vi/nang-cap-0.65-len-0.66.md`](../vi/nang-cap-0.65-len-0.66.md)。
- `0.64` → `v0.65.0` アップグレードガイド（リリース済み 2026-12-26、ベトナム語、単一引数 `map.get`/`has` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.64-len-0.65.md`](../vi/nang-cap-0.64-len-0.65.md)。
- `0.63` → `v0.64.0` アップグレードガイド（リリース済み 2026-12-26、ベトナム語、引数なし `.len()` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.63-len-0.64.md`](../vi/nang-cap-0.63-len-0.64.md)。
- `0.62` → `v0.63.0` アップグレードガイド（リリース済み 2026-12-26、ベトナム語、単純変数の複合代入 `x += rhs` 高速経路、`vis migrate` なし）: [`../vi/nang-cap-0.62-len-0.63.md`](../vi/nang-cap-0.62-len-0.63.md)。
- `0.61` → `v0.62.0` アップグレードガイド（リリース済み 2026-12-26、ベトナム語、10 進整数リテラル高速経路 + `_` なし float の一時割り当て廃止、`vis migrate` なし）: [`../vi/nang-cap-0.61-len-0.62.md`](../vi/nang-cap-0.61-len-0.62.md)。
- `0.60` → `v0.61.0` アップグレードガイド（2026-12-26、ベトナム語、`xs[i]=v` env 直接書き込み、`vis migrate` なし）: [`../vi/nang-cap-0.60-len-0.61.md`](../vi/nang-cap-0.60-len-0.61.md)。
- `0.59` → `v0.60.0` アップグレードガイド（2026-12-26、前版、`HExpr::Interp` O(1) 容量見積もり、`vis migrate` なし）: [`../vi/nang-cap-0.59-len-0.60.md`](../vi/nang-cap-0.59-len-0.60.md)。
- `0.56` → `v0.57.0` アップグレードガイド（2026-12-26、前版、`worker_tick` 分割、`vis migrate` なし）: [`../vi/nang-cap-0.56-len-0.57.md`](../vi/nang-cap-0.56-len-0.57.md)。
- `0.55` → `v0.56.0` アップグレードガイド（2026-12-26、前版、`charge` 分割、`vis migrate` なし）: [`../vi/nang-cap-0.55-len-0.56.md`](../vi/nang-cap-0.55-len-0.56.md)。
- `0.54` → `v0.55.0` アップグレードガイド（2026-12-26、ベトナム語、予算オフ時の `charge` 省略、`vis migrate` なし）: [`../vi/nang-cap-0.54-len-0.55.md`](../vi/nang-cap-0.54-len-0.55.md)。
- `0.53` → `v0.54.0` アップグレードガイド（2026-12-26、ベトナム語、`x = x + rhs` fast-path、`vis migrate` なし）: [`../vi/nang-cap-0.53-len-0.54.md`](../vi/nang-cap-0.53-len-0.54.md)。前版 `0.52` → `v0.53.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.52-len-0.53.md`](../vi/nang-cap-0.52-len-0.53.md)。前版 `0.51` → `v0.52.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.51-len-0.52.md`](../vi/nang-cap-0.51-len-0.52.md)。前版 `0.50` → `v0.51.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.50-len-0.51.md`](../vi/nang-cap-0.50-len-0.51.md)。前版 `0.49` → `v0.50.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.49-len-0.50.md`](../vi/nang-cap-0.49-len-0.50.md)。前版 `0.48` → `v0.49.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.48-len-0.49.md`](../vi/nang-cap-0.48-len-0.49.md)。前版 `0.47` → `v0.48.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.47-len-0.48.md`](../vi/nang-cap-0.47-len-0.48.md)。前版 `0.46` → `v0.47.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.46-len-0.47.md`](../vi/nang-cap-0.46-len-0.47.md)。前版 `0.45` → `v0.46.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.45-len-0.46.md`](../vi/nang-cap-0.45-len-0.46.md)。前版 `0.44` → `v0.45.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.44-len-0.45.md`](../vi/nang-cap-0.44-len-0.45.md)。前版 `0.43` → `v0.44.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.43-len-0.44.md`](../vi/nang-cap-0.43-len-0.44.md)。前版 `0.42` → `v0.43.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.42-len-0.43.md`](../vi/nang-cap-0.42-len-0.43.md)。前版 `0.41` → `v0.42.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.41-len-0.42.md`](../vi/nang-cap-0.41-len-0.42.md)。前版 `0.40` → `v0.41.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.40-len-0.41.md`](../vi/nang-cap-0.40-len-0.41.md)。前版 `0.39` → `v0.40.0`（2026-12-26、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.39-len-0.40.md`](../vi/nang-cap-0.39-len-0.40.md)。前版 `0.38` → `v0.39.0`（2026-12-25、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.38-len-0.39.md`](../vi/nang-cap-0.38-len-0.39.md)。前版 `0.37` → `v0.38.0`（2026-12-25、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.37-len-0.38.md`](../vi/nang-cap-0.37-len-0.38.md)。前版 `0.36` → `v0.37.0`（2026-12-25、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.36-len-0.37.md`](../vi/nang-cap-0.36-len-0.37.md)。前版 `0.35` → `v0.36.0`（2026-12-25、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.35-len-0.36.md`](../vi/nang-cap-0.35-len-0.36.md)。前版 `0.34` → `v0.35.0`（2026-12-25、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.34-len-0.35.md`](../vi/nang-cap-0.34-len-0.35.md)。前版 `0.33` → `v0.34.0`（2026-12-25、ベトナム語、`vis migrate` なし）: [`../vi/nang-cap-0.33-len-0.34.md`](../vi/nang-cap-0.33-len-0.34.md)。前版 `0.32` → `v0.33.0`: [`../vi/nang-cap-0.32-len-0.33.md`](../vi/nang-cap-0.32-len-0.33.md)。`0.31` → `v0.32.0`: [`../vi/nang-cap-0.31-len-0.32.md`](../vi/nang-cap-0.31-len-0.32.md)。`0.30` → `v0.31.0`: [`../vi/nang-cap-0.30-len-0.31.md`](../vi/nang-cap-0.30-len-0.31.md)。`0.29` → `v0.30.0`: [`../vi/nang-cap-0.29-len-0.30.md`](../vi/nang-cap-0.29-len-0.30.md)。`0.28` → `v0.29.0`: [`../vi/nang-cap-0.28-len-0.29.md`](../vi/nang-cap-0.28-len-0.29.md)。`0.27` → `v0.28.0`: [`../vi/nang-cap-0.27-len-0.28.md`](../vi/nang-cap-0.27-len-0.28.md)。`0.26` → `v0.27.0`: [`../vi/nang-cap-0.26-len-0.27.md`](../vi/nang-cap-0.26-len-0.27.md)。`0.25` → `v0.26.0`: [`../vi/nang-cap-0.25-len-0.26.md`](../vi/nang-cap-0.25-len-0.26.md)。`0.24` → `v0.25.0`: [`../vi/nang-cap-0.24-len-0.25.md`](../vi/nang-cap-0.24-len-0.25.md)。`0.23` → `v0.24.0`: [`../vi/nang-cap-0.23-len-0.24.md`](../vi/nang-cap-0.23-len-0.24.md)。`0.22` → `v0.23.0`: [`../vi/nang-cap-0.22-len-0.23.md`](../vi/nang-cap-0.22-len-0.23.md)。`0.21` → `v0.22.0`: [`../vi/nang-cap-0.21-len-0.22.md`](../vi/nang-cap-0.21-len-0.22.md)。`0.20` → `v0.21.0`: [`../vi/nang-cap-0.20-len-0.21.md`](../vi/nang-cap-0.20-len-0.21.md)。`0.19` → `v0.20.0`: [`../vi/nang-cap-0.19-len-0.20.md`](../vi/nang-cap-0.19-len-0.20.md)。`0.18` → `v0.19.0`: [`../vi/nang-cap-0.18-len-0.19.md`](../vi/nang-cap-0.18-len-0.19.md)。`0.17` → `v0.18.0`: [`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md)。履歴 `0.16` → `v0.17.0`: [`../vi/nang-cap-0.16-len-0.17.md`](../vi/nang-cap-0.16-len-0.17.md)。履歴 `0.15` → `v0.16.0`: [`../vi/nang-cap-0.15-len-0.16.md`](../vi/nang-cap-0.15-len-0.16.md)。履歴 `0.14` → `v0.15.0`: [`../vi/nang-cap-0.14-len-0.15.md`](../vi/nang-cap-0.14-len-0.15.md)。履歴 `0.13` → `v0.14.0`: [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md)。
- [ブラウザ Playground](https://viscript.vifast.org/ja/playground) では、ローカルインストールなしで ViScript を WebAssembly 上で実行できる。
- 完全な文書一覧（ベトナム語版が正本）は [`../README.md`](../README.md) を参照。
