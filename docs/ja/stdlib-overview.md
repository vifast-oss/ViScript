<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 標準ライブラリ概要

[Tiếng Việt](../README.md) · [English](../en/stdlib-overview.md) · **日本語** · [简体中文](../zh/stdlib-overview.md) · [한국어](../ko/stdlib-overview.md)

`main`（`v0.90.0`、2026-12-26：**35 モジュール 665 関数**；履歴 `v0.55.0` は 665 関数/35 モジュール、`v0.52.0` は 665 関数/35 モジュール、`v0.49.0` は 665 関数/35 モジュール、`v0.48.0` は 665 関数/35 モジュール、`v0.47.0` は 665 関数/35 モジュール、`v0.46.0` は 665 関数/35 モジュール、`v0.45.0` は 665 関数/35 モジュール、`v0.44.0` は 665 関数/35 モジュール、`v0.43.0` は 665 関数/35 モジュール、`v0.42.0` は 663 関数/35 モジュール、`v0.41.0` は 661 関数/35 モジュール、`v0.40.0` は 657 関数/35 モジュール、`v0.39.0` は 654 関数/35 モジュール、`v0.38.0` は 648 関数/35 モジュール、`v0.37.0` は 643 関数/35 モジュール、`v0.36.0` は 642 関数/35 モジュール、`v0.35.0` は 641 関数/35 モジュール、`v0.34.0` は 640 関数/35 モジュール、`v0.33.0` は 639 関数/35 モジュール、`v0.32.0` は 637 関数/35 モジュール、`v0.31.0` は 635 関数/35 モジュール、`v0.30.0` は 632 関数/35 モジュール、`v0.29.0` は 630 関数/35 モジュール、`v0.28.0` は 627 関数/35 モジュール、`v0.27.0` は 624 関数/35 モジュール、`v0.26.0` は 621 関数/35 モジュール、`v0.25.0` は 618 関数/35 モジュール、`v0.24.0` は 615 関数/35 モジュール、`v0.23.0` は 612 関数/35 モジュール、`v0.22.0` は 610 関数/35 モジュール、`v0.21.0` は 608 関数/35 モジュール、`v0.20.0` は 605 関数/35 モジュール、`v0.19.0` は 603 関数/35 モジュール、`v0.18.0` は 601 関数/35 モジュール、`v0.17.0` は 599 関数/35 モジュール、`v0.16.0` は 597 関数/35 モジュール、`v0.15.0` は 594/35、`v0.14.0` は 565/34、`v0.13.0` は 502/34、`v0.12.0` は 461/29）：現在の面は **35 モジュール 665 関数**（`665 = 273 Result + 70 Option + 322 非チャネル`）。`v0.7.0` は 457 関数/29 モジュールで公開 API を凍結し、`v0.8.0` では `proc.spawn_with`、`bytes.get`、`list.get_or`、`base64.encode_bytes`、`base64.decode_bytes` を追加し、`path.is_abs` を削除した（`path.is_absolute` を使用）。完全なシグネチャ一覧はリポジトリの `agent/API-STD.txt` に生成され、Web の[リファレンスページ](https://viscript.vifast.org/ja/guide/reference)でフィルタ付きで参照できる。

## `main` 未リリース（`ST-1703` 後・`v0.90.0` 向け）

`bytes` 高速経路を拡張（`bytes_contains_nhanh` に `eq_ignore_ascii_case`/`strip_prefix`/`strip_suffix`/`remove_prefix`/`remove_suffix`、`coll_nhanh` に `to_ascii_lowercase`/`to_ascii_uppercase`; `VD-1204`、`ADR-121`）。テスト `st1703_bytes_affix_nhanh`、`vis-interp --lib` 36/36、リリースバイナリ A/B interp 21 ペア（`taskset -c 3`）: bytesaffix 293→148 ms (−49.49%, 145 ms), strreplace −3.57% (2 ms), collops +4.55% (3 ms), strmisc +2.11% (2 ms), strsplit −1.68% (3 ms), strlookup +1.35% (3 ms), listmap +1.17% (2 ms), bytesidx +0.89% (1 ms), bytesops 0.00%, strparse −1.32% (2 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts 0.00%, strends −1.82% (1 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 −1.11% (4 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +2.99% (2 ms), opt-bench −4.17% (1 ms), mapbench 0.00%、stdout 一致。`API-STD = 665/35` 不変、`vis migrate` なし。

## 履歴: `v0.89.0`（2026-12-26 リリース）

2 引数 `str.replace`/`replace_first`/`replace_last` 高速経路を `str_thay_nhanh`（`goi_ham_str.rs`、`eval_call` から呼び出し; `from`/`to` 1 回評価、`replace` 非重複、空 `from` は Rust 準拠、`kiem_ket_thay` 同様の `STR_MAX_BYTES` 検査と `builtin::method` フォールバック; `VD-1202`、`ADR-120`）に追加。テスト `st1700_str_replace_nhanh`、`vis-interp --lib` 35/35、リリースバイナリ A/B interp 21 ペア（`taskset -c 3`）: strreplace 123→56 ms (−54.47%, 67 ms), collops −2.94% (2 ms), strmisc −1.04% (1 ms), strsplit +1.13% (2 ms), strlookup −0.89% (2 ms), listmap −1.14% (2 ms), bytesidx 0.00%, bytesops −1.35% (1 ms), strparse +2.01% (3 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims +2.22% (1 ms), strpreds/strascii 0.00%, strstarts −1.82% (1 ms), strends/strcontains 0.00%, listbench47 +0.93% (1 ms), showbench46 +0.82% (3 ms layout), pushbench −1.27% (1 ms), setaddbench −2.50% (1 ms), mapinsbench −4.29% (3 ms), opt-bench/mapbench 0.00%、stdout 一致。`API-STD = 665/35` 不変、`vis migrate` なし。

## 履歴: `v0.88.0`（2026-12-26 リリース）

引数なし `map.keys`/`map.values`、`list.reverse`（CoW）、`bytes.hex`/`bytes.list`/`bytes.reverse` の高速経路を helper `coll_nhanh`（`goi_ham_coll.rs`、`eval_call` から呼び出し; `VD-1200`、`ADR-119`）に追加。テスト `st1697_coll_nhanh`、`vis-interp --lib` 34/34、リリースバイナリ A/B interp 21 ペア（`taskset -c 3`）: collops 137→68 ms (−50.36%, 69 ms), strmisc +1.04% (1 ms), strsplit −1.13% (2 ms), strlookup +1.36% (3 ms), listmap −1.70% (3 ms), bytesidx +2.80% (3 ms), bytesops +1.37% (1 ms), strparse +1.38% (2 ms), strmeta +2.33% (1 ms), strupplow +1.92% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii 0.00%, strstarts −1.82% (1 ms), strends −1.79% (1 ms), strcontains −3.09% (3 ms), listbench47 −0.93% (1 ms), showbench46 −2.20% (8 ms layout), pushbench +3.95% (3 ms), setaddbench +2.56% (1 ms), mapinsbench +2.99% (2 ms), opt-bench/mapbench 0.00%、stdout 一致。`API-STD = 665/35` 不変、`vis migrate` なし。

## 履歴: `v0.87.0`（2026-12-26 リリース）

`str` 高速経路を `goi_ham_str.rs` に集約し、`split`（空 sep は VS 準拠で scalar 分割）、`trim_matches`/`trim_start_matches`/`trim_end_matches`（scalar 集合）、`lines`、`split_whitespace` を追加（`VD-1198`、`ADR-118`）。テスト `st1694_str_split_trim_matches_nhanh`、`vis-interp --lib` 33/33、リリースバイナリ A/B interp 21 ペア（`taskset -c 3`）: strmisc 204→97 ms (−52.45%, 107 ms), strsplit +2.91% (5 ms), strlookup +2.14% (5 ms), listmap +2.38% (4 ms), bytesidx +0.94% (1 ms), bytesops −1.35% (1 ms), strparse +2.10% (3 ms), strmeta −2.22% (1 ms), strupplow/strtrims/strpreds/strascii/strstarts/strends 0.00%, strcontains +1.09% (1 ms), listbench47 0.00%, showbench46 −1.11% (4 ms layout), pushbench +1.23% (1 ms), setaddbench/mapinsbench/mapbench 0.00%, opt-bench −4.17% (1 ms)、stdout 一致。`API-STD = 665/35` 不変、`vis migrate` なし。

## 履歴: `v0.86.0`（2026-12-26 リリース）

単一引数 `str` の高速経路（`remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches`）を `str_nhanh`（本体 `goi_ham_str.rs`、`eval_call` から呼び出し、引数 1 回評価、不一致 remove は元の文字列、split once は正確に 2 部分、非重複 matches と Rust 互換の空 needle; `VD-1196`、`ADR-117`）に拡張。テスト `st1691_str_split_nhanh`、`vis-interp --lib` 32/32、リリースバイナリ A/B interp 21 ペア（`taskset -c 3`）: strsplit 281→174 ms (−38.08%, 107 ms), strlookup 0.00%, listmap −1.75% (3 ms), bytesidx −0.93% (1 ms), bytesops +1.37% (1 ms), strparse −2.05% (3 ms), strmeta −2.33% (1 ms), strupplow/strtrims/strpreds 0.00%, strascii +2.17% (1 ms), strstarts 0.00%, strends +5.26% (3 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 +0.57% (2 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +1.54% (1 ms), opt-bench/mapbench 0.00%、stdout 一致。`API-STD = 665/35` 不変、`vis migrate` なし。

## 履歴: `v0.85.0`（2026-12-26 リリース）

単一引数 `str` の高速経路（`contains`/`starts_with`/`ends_with`/`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix`）を `str_nhanh`（本体 `goi_ham_str.rs`、`eval_call` から呼び出し、引数 1 回評価、Unicode scalar の find/rfind、Rust 互換の空 needle、strip Option; `VD-1194`、`ADR-116`）に拡張。テスト `st1688_str_find_nhanh`、`vis-interp --lib` 31/31、リリースバイナリ A/B interp 21 ペア（`taskset -c 3`）: strlookup 330→216 ms (−34.55%, 114 ms), listmap −1.62% (3 ms), bytesidx −0.86% (1 ms), bytesops 0.00%, strparse 0.00%, strmeta −4.17% (2 ms), strupplow −1.96% (1 ms), strtrims −2.22% (1 ms), strpreds/strascii 0.00%, strstarts +1.85% (1 ms), strends 0.00%, strcontains +1.10% (1 ms), listbench47 −0.93% (1 ms), showbench46 −1.67% (6 ms layout), pushbench/setaddbench 0.00%, mapinsbench −1.49% (1 ms), opt-bench −3.85% (1 ms), mapbench 0.00%、stdout 一致。`API-STD = 665/35` 不変、`vis migrate` なし。

## 履歴: `v0.84.0`（2026-12-26 リリース）

単一引数 `list.contains`/`index_of`/`last_index_of`（`goi_ham_list.rs` の `list_tim_nhanh`）、`map.contains_key`（`map_get_has_nhanh` 拡張）、`bytes.get(i)`（`goi_ham_bytes.rs` の `bytes_get_nhanh`）を interpreter の `eval_call` から高速化（引数 1 回評価、構造 `eq`、負数/範囲外 ⇒ None; `VD-1192`、`ADR-115`）。テスト `st1685_list_map_lookup_nhanh`、`vis-interp --lib` 30/30、リリースバイナリ A/B interp 21 ペア（`taskset -c 3`）: listmap 276→173 ms (−37.32%, 103 ms), bytesidx −0.93% (1 ms), bytesops 0.00%, strparse −0.68% (1 ms), strmeta 0.00%, strupplow +2.00% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts/strends/strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 +1.63% (6 ms layout), pushbench −1.32% (1 ms), setaddbench/mapinsbench/opt-bench/mapbench 0.00%、stdout 一致。`API-STD = 665/35` 不変、`vis migrate` なし。

## 履歴: `v0.83.0`（2026-12-26 リリース）

単一引数 `bytes` の 4 メソッド（`index_of`、`count`、`find_ignore_ascii_case`、`count_ignore_ascii_case`）を helper `bytes_contains_nhanh` に追加（helper `bytes_contains_nhanh`、本体 `goi_ham_bytes.rs`、`eval_call` から呼び出し、`VD-1190`、`ADR-114`、API/ABI 変更なし、`vis migrate` なし）：引数を 1 回評価、空 needle の `contains` は true、case 変種は `eq_ignore_ascii_case`；R5c `format!` 2 回 + `Vec` args + ディスパッチを除去；テスト `st1682_bytes_idx_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：bytesidx 187→108 ms (−42.25%, 79 ms), bytesops +1.35% (1 ms), strparse +1.35% (1 ms), strmeta/strupplow/strtrims/strpreds/strascii/strstarts/strends/push/setadd/mapins 0.00%, strcontains +1.10% (1 ms), list +0.94% (1 ms), show +1.39% (5 ms layout), opt +4.17% (1 ms), map −5.00% (1 ms)、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.82-bidx-0.83.md`](../vi/nang-cap-0.82-bidx-0.83.md)。

## 履歴: `v0.82.0`（2026-12-26 リリース）

単一引数 `bytes` 述語 6 種（`starts_with`、`ends_with`、`contains`、`starts_with_ignore_ascii_case`、`ends_with_ignore_ascii_case`、`contains_ignore_ascii_case`）の高速経路（helper `bytes_contains_nhanh`、本体 `goi_ham_bytes.rs`、`eval_call` から呼び出し、`VD-1188`、`ADR-113`、API/ABI 変更なし、`vis migrate` なし）：引数を 1 回評価、空 needle の `contains` は true、case 変種は `eq_ignore_ascii_case`；R5c `format!` 2 回 + `Vec` args + ディスパッチを除去；テスト `st1679_bytes_pred_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：bytesops 194→75 ms (−61.34%, 119 ms), strparse +0.68% (1 ms), strmeta +2.27% (1 ms), strupplow +1.92% (1 ms), strtrims −2.13% (1 ms), strpreds/strascii/strstarts/strcontains/push/setadd/map 0.00%, strends +5.36% (3 ms), list −0.93% (1 ms), show +1.08% (4 ms layout), mapins +1.43% (1 ms), opt +4.00% (1 ms)、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.81-bytes-0.82.md`](../vi/nang-cap-0.81-bytes-0.82.md)。

## 履歴: `v0.81.0`（2026-12-26 リリース）

引数なし `str.parse_int`/`str.parse_float`/`str.parse_bool` 高速経路（`eval_call` の helper `str_parse_nhanh`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1186`、`ADR-112`、API/ABI 変更なし、`vis migrate` なし）：`Option` từ `parse::<i64>()`, `f64` hữu hạn và bool `true`/`false`；R5c `format!` 2 回 + `Vec` args + ディスパッチを除去；テスト `st1676_str_parse_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：strparse 220→154 ms (−30.00%, 66 ms), strmeta −2.33% (1 ms), strupplow +2.00% (1 ms), strtrims/strpreds/strstarts/list/setadd/opt/map 0.00%, strascii +2.22% (1 ms), strends −1.79% (1 ms), strcontains +4.21% (4 ms bimodal; rerun 0.00%), show +1.65% (6 ms layout), push −1.30% (1 ms), mapins −2.94% (2 ms)、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.80-parse-0.81.md`](../vi/nang-cap-0.80-parse-0.81.md)。

## 履歴: `v0.80.0`（2026-12-26 リリース）

引数なし `str.byte_len`/`str.char_count`/`str.reverse` 高速経路（`eval_call` の helper `str_meta_nhanh`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1184`、`ADR-111`、API/ABI 変更なし、`vis migrate` なし）：`s.len()`/`s.chars().count()`/`s.chars().rev().collect()`；R5c `format!` 2 回 + `Vec` args + ディスパッチを除去；テスト `st1673_str_meta_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：strmeta 130→43 ms (−66.92%, 87 ms), strupplow +2.00% (1 ms), strtrims +2.08% (1 ms), strpreds −2.13% (1 ms), strascii/strstarts/strends/strcontains 0.00%, list −1.80% (2 ms), show −1.57% (6 ms layout), push 0.00%, setadd −2.44% (1 ms), mapins −1.39% (1 ms), opt/map 0.00%、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.79-meta-0.80.md`](../vi/nang-cap-0.79-meta-0.80.md)。

## 履歴: `v0.79.0`（2026-12-26 リリース）

引数なし `str.upper`/`str.lower` 高速経路（`eval_call` の helper `str_case_nhanh`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1182`、`ADR-110`、API/ABI 変更なし、`vis migrate` なし）：Unicode `to_uppercase`/`to_lowercase`；`STR_MAX_BYTES` 超過時は `builtin::method` に戻して trap 保持；R5c `format!` 2 回 + `Vec` args + ディスパッチを除去；テスト `st1670_str_case_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：strupplow 56→50 ms (−10.71%, 6 ms), strtrims −2.13% (1 ms), strpreds/strascii/strends/list/push/setadd/map 0.00%, strstarts +1.85% (1 ms), strcontains −1.05% (1 ms), show −1.64% (6 ms layout), mapins +3.03% (2 ms), opt +4.35% (1 ms)、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.78-upper-0.79.md`](../vi/nang-cap-0.78-upper-0.79.md)。

## 履歴: `v0.78.0`（2026-12-26 リリース）

引数なし `str.trim`/`trim_start`/`trim_end` 高速経路（`eval_call` の helper `str_trim_nhanh`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1180`、`ADR-109`、API/ABI 変更なし、`vis migrate` なし）：Rust `str::trim*`（Unicode）；1 バイトも削らない場合（`t.len() == s.len()`）は `String` を確保せず `recv` を返す；R5c `format!` 2 回 + `Vec` args + ディスパッチを除去；テスト `st1667_str_trim_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：strtrims 107→50 ms (−53.27%; rerun 99→47 ms −52.53%), strpreds +2.27% (1 ms), strascii 0.00%, strstarts/strends +1.85% (1 ms), strcontains +1.05% (1 ms), list −1.80% (2 ms), show +1.08% (4 ms layout), push/setadd/opt/map 0.00%, mapins +1.49% (1 ms)、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.77-trim-0.78.md`](../vi/nang-cap-0.77-trim-0.78.md)。

## 履歴: `v0.77.0`（2026-12-26 リリース）

引数なし `str` 述語 7 種（`is_ascii`、`is_ascii_digit`、`is_ascii_alphabetic`、`is_ascii_alphanumeric`、`is_ascii_whitespace`、`is_alphabetic`、`is_blank`）の高速経路（`eval_call` の共通 helper `str_pred_nhanh`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1178`、`ADR-108`、API/ABI 変更なし、`vis migrate` なし）：R5c `format!` 2 回 + `Vec` args + ディスパッチを除去；stdlib 契約維持（空：`is_ascii`/`is_blank` true、`is_ascii_*` 4 種 false、`is_alphabetic` は Unicode）；テスト `st1664_str_pred_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：strpreds 121→43 ms (−64.46%), strascii/strstarts/strends 0.00%, strcontains bimodal first 94→99 (+5.32%, rerun 91→92 +1.10%, rerun3 91→91 0.00%), list 107→107 0.00%, show 363→367 (+1.10%, 4 ms layout, rerun +0.55%), push 76→75 (−1.32%, 1 ms), setadd 38→38 0.00%, mapins 68→67 (−1.47%, 1 ms), opt/map 0.00%、stdout 一致；strcontains 再実行 +1.10%（1 ms）/ 0.00%、show 再実行 +0.55%（2 ms）。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.76-pred-0.77.md`](../vi/nang-cap-0.76-pred-0.77.md)。

## 履歴: `v0.76.0`（2026-12-26 リリース）

引数なし `str.is_ascii()` 高速経路（`eval_call` 分岐、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1176`、`ADR-107`、API/ABI 変更なし、`vis migrate` なし）：`Str` receiver・`name == "is_ascii"`・引数なし・named なしで `Bool(s.is_ascii())` を返却；R5c `format!` 2 回 + `Vec` args + ディスパッチを除去；テスト `st1661_str_is_ascii_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：strascii 97→45 ms (−53,61%), strstarts/strends 0,00%, strcontains 92→91 (−1,09%, 1 ms), list 110→111 (+0,91%, 1 ms), show 363→368 (+1,38%, 5 ms layout), push 0,00%, setadd 38→37 (−2,63%, 1 ms), mapins/opt/map 0,00%、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.75-isascii-0.76.md`](../vi/nang-cap-0.75-isascii-0.76.md)。

## 履歴: `v0.75.0`（2026-12-26 リリース）

単一引数 `str.starts_with`/`str.ends_with` 高速経路（`eval_call` helper `#[inline(never)] str_contains_nhanh` に `name` 追加、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1174`、`ADR-106`、API/ABI 変更なし、`vis migrate` なし）：引数を一度評価し `Bool` 返却、型違いは `builtin::method` フォールバックで trap 維持；R5c `format!` 2 回 + `Vec` args を除去；テスト `st1658_str_starts_ends_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：{AB}、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.74-prefix-0.75.md`](../vi/nang-cap-0.74-prefix-0.75.md)。

## 履歴: `v0.74.0`（2026-12-26 リリース）

単一引数 `str.contains(sub)` 高速経路（`eval_call` helper `#[inline(never)] str_contains_nhanh`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1172`、`ADR-105`、API/ABI 変更なし、`vis migrate` なし）：`Str` receiver・`name == "contains"`・位置引数 1 個・named なしで引数を一度評価し `Bool(s.contains(sub))` を返す；型違いは `builtin::method` フォールバックで trap 維持；テスト `st1655_str_contains_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：strcontains 107→92 ms（−14.02%）、strupper 59→60 ms（+1.69%、1 ms）、listbench47 0.00%、showbench46 再実行 0.00%（初回 +6.41% レイアウト/バイモーダル — 正直に報告）、push/setadd/setrm/mapbench 0.00%、mapinsbench −10.47% レイアウト、opt-bench +3.70%（1 ms ノイズ）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.73-contains-0.74.md`](../vi/nang-cap-0.73-contains-0.74.md)。

## 履歴: `v0.73.0`（2026-12-26 リリース）

`StdId::from_name` による `sig_of(std/*)` O(1) 検索（`crates/vis-hir/src/stdlib/api.rs`、`VD-1170`、`ADR-104`、API/ABI 変更なし、`vis migrate` なし）：665 要素の `FUNCS.iter().find` 線形走査を `StdId::from_name(name).map(|id| &FUNCS[id.index()])` に置換；結果同一、VM 不変；テスト `st1652_sig_of_tra_nhanh`；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：mapinsbench 132→65 ms（−50.76%）、maprmbench 162→79 ms（−51.23%）、setaddbench 42→38 ms（−9.52%、4 ms）、setrmbench 50→43 ms（−14.00%、7 ms）、listbench47 108→107 ms（−0.93%、1 ms）、showbench46 365→359 ms（−1.64%、6 ms）、pushbench 76→76 ms（0.00%）、opt-bench 23→23 ms（0.00%）、mapbench 19→19 ms（0.00%）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.72-std-lookup-0.73.md`](../vi/nang-cap-0.72-std-lookup-0.73.md)。

## 履歴: `v0.72.0`（2026-12-26 リリース）

単一引数 `set.add(v)`/`set.remove(v)` 高速経路（`eval_call` helper `#[inline(never)] set_add_remove_nhanh`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1168`、`ADR-103`、API/ABI 変更なし、`vis migrate` なし）：`Set` receiver・位置引数 1 個・named なし・`add|remove` のとき引数を一度評価し、`gan` が目標 var と一致すれば `tach_o`、その後 `Rc::make_mut(&mut rc).insert(arg)` / `.remove(&arg)`；他は `builtin::method` へフォールバック；テスト `st1649_set_add_remove_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：setaddbench 41→37 ms（−9.76%）、setrmbench 47→39 ms（−17.02%）、pushbench 76→76 ms（0.00%）、listbench47 111→110 ms（−0.90%、1 ms）、showbench46 357→362 ms（+1.40%、5 ms レイアウト — 正直に報告）、opt-bench 23→23 ms（0.00%）、mapbench 19→19 ms（0.00%）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.71-set-add-0.72.md`](../vi/nang-cap-0.71-set-add-0.72.md)。

## 履歴: `v0.71.0`（2026-12-26 リリース）

単一引数 `list.push(v)` 高速経路（`eval_call` helper `#[inline(never)] list_push_nhanh`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1166`、`ADR-102`、API/ABI 変更なし、`vis migrate` なし）：`List` receiver・`name == "push"`・`push_depth == 0`・位置引数 1 個で named なしのとき引数を一度評価し `Rc::make_mut(rc).push(arg)` で直接更新（正しい CoW）、独立 `var` 書き戻しを維持して `Value::List` を返す；他は `builtin::method` へフォールバック；テスト `st1646_list_push_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：pushbench 94→77 ms（−18.09%）、listbench47 108→106 ms（−1.85%、2 ms）、showbench46 361→358 ms（−0.83%、3 ms）、opt-bench 24→24 ms（0.00%）、mapbench 19→19 ms（0.00%）、callbench 315→326 ms（+3.49%、11 ms レイアウト/バイモーダル — 正直に報告、再実行 +0.33%）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.70-push-0.71.md`](../vi/nang-cap-0.70-push-0.71.md)。

## 履歴: `v0.70.0`（2026-12-26 リリース）

名前付き関数呼び出し `call_hfn_than` の一時 `Vec` プール（`Interp` 末尾の `truoc_pool: Vec<Vec<u32>>`、`old_pool: Vec<Vec<(u32, Option<Value>)>>`、`crates/vis-interp/src/interp.rs` + `goi_ham.rs`、`VD-1164`、`ADR-101`、API/ABI 変更なし、`vis migrate` なし）：`old`/`truoc` を再利用し、毎回の SipHash `HashSet` を同じキー集合を保つ再利用可能な線形 `Vec<u32>` に置換；ネスト呼び出しは別のプールバッファを使用；テスト `st1643_pool_goi_ham_don_bien_cuc_bo`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：callbench 402→307 ms（−23.63%）、listbench47 108→108 ms（0.00%）、showbench46 356→361 ms（+1.40%、5 ms レイアウト — 正直に報告）、opt-bench 23→23 ms（0.00%）、mapbench 19→19 ms（0.00%）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.69-pool-0.70.md`](../vi/nang-cap-0.69-pool-0.70.md)。

## 履歴: `v0.69.0`（2026-12-26 リリース）

単一引数 `set.union/intersect/diff` 高速経路 + `set` helper 共通化（`eval_call` helper `#[inline(never)] set_nhanh`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1162`、`ADR-100`、API/ABI 変更なし、`vis migrate` なし）：`Set` receiver + 引数 1 個・named なしで `has` は `Bool`、3 演算は `union_voi`/`loc_giu` で新 `Set` 返却、他は `builtin::method` へフォールバック — VM と同調；テスト `st1640_set_ops_nhanh`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：setopsbench 34→32 ms（−5.88%）、listbench47 116→115 ms（−0.86%、1 ms）、showbench46 355→358 ms（+0.85%、3 ms — 正直に報告）、opt-bench 24→23 ms（−4.17%、1 ms ノイズ）、mapbench 19→19 ms（0.00%）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.68-set-0.69.md`](../vi/nang-cap-0.68-set-0.69.md)。

## 履歴: `v0.68.0`（2026-12-26 リリース）

単一引数 `set.has(k)` 高速経路（`eval_call` helper `#[inline(never)] set_has_nhanh`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1160`、`ADR-099`、API/ABI 変更なし、`vis migrate` なし）：`Set` でキーを 1 回評価して `Bool` 返却、`builtin::method` ディスパッチと引数 `Vec` を省略；他型/引数ありは旧経路 — VM と同調；テストは空値を検証；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：sethasbench 51→49 ms（−3.92%）、listbench47 110→110 ms（+0.94%、1 ms）、showbench46 365→360 ms（+0.56%、2 ms — 正直に報告）、opt-bench 23→23 ms（0.00%）、mapbench 19→19 ms（0.00%）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.67-len-0.68.md`](../vi/nang-cap-0.67-len-0.68.md)。

## 履歴: `v0.67.0`（2026-12-26 リリース）

引数なし `.is_empty()` 高速経路（`eval_call` helper `#[inline(never)] is_empty_nhanh`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1158`、`ADR-098`、API/ABI 変更なし、`vis migrate` なし）：`str`/`list`/`map`/`set` で `Bool` を直接返却、`builtin::method` ディスパッチと引数 `Vec` を省略；他型/引数ありは旧経路 — VM と同調；テストは空値を検証；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：isemptybench 61→45 ms（−26.23%）、listbench47 106→107 ms（+0.94%、1 ms）、showbench46 359→361 ms（+0.56%、2 ms — 正直に報告）、opt-bench 23→23 ms（0.00%）、mapbench 19→19 ms（0.00%）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.66-len-0.67.md`](../vi/nang-cap-0.66-len-0.67.md)。

## 履歴: `v0.66.0`（2026-12-26 リリース）

interpreter の ASCII 文字列 `.len()` 高速化（`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1156`、`ADR-097`、API/ABI 変更なし、`vis migrate` なし）：引数なし `.len()` の `Value::Str` 分岐を `is_ascii() ⇒ s.len()`、非 ASCII は `chars().count()` にし VM `try_fast_call_method` と同調；テストは Unicode `héllo` と ASCII `abc` を検証；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：showbench46 365→359 ms（−1.64%）、listbench47 110→111 ms（+0.91%、1 ms）、mapbench 19→19 ms（0.00%）、opt-bench 24→23 ms（−4.17%、1 ms 対象外は正直に報告）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.65-len-0.66.md`](../vi/nang-cap-0.65-len-0.66.md)。

## 履歴: `v0.65.0`（2026-12-26 リリース）

単一引数 `map.get(k)`/`map.has(k)` 高速経路（`eval_call` helper `#[inline(never)] map_get_has_nhanh`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1154`、`ADR-096`、API/ABI 変更なし、`vis migrate` なし）：receiver `Value::Map` + `get`/`has` + 引数 1 個・named なしならキーを 1 回評価して `Value::opt`/`Bool` 返却；他は `builtin::method`；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：opt-bench 24→23 ms（−4.17%）、listbench47 107→107 ms（0.00%）、mapbench 19→19 ms（0.00%）、showbench46 365→368 ms（+0.82%、3 ms、正直に報告）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.64-len-0.65.md`](../vi/nang-cap-0.64-len-0.65.md)。

## 履歴: `v0.64.0`（2026-12-26 リリース）

引数なし `.len()` メソッド呼び出し高速経路（`eval_call`、`crates/vis-interp/src/interp/goi_ham.rs`、`VD-1152`、`ADR-095`、API/ABI 変更なし、`vis migrate` なし）：receiver 評価後、`str`（Unicode scalar 数）/`bytes`/`list`/`map`/`set` で `Int` を直接返し、`builtin::method` ディスパッチと引数 `Vec` を省略；他型/引数ありは旧経路；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：showbench46 403→369 ms（−8.44%）、listbench47 108→108 ms（0.00%）、opt-bench 23→23 ms（0.00%）、mapbench 19→19 ms（0.00%）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.63-len-0.64.md`](../vi/nang-cap-0.63-len-0.64.md)。

## 履歴: `v0.63.0`（2026-12-26 リリース）

単純変数の複合代入 `x += rhs` 高速経路（`HStmt::Assign` の `AssignOp::Add` + `Var(id)`、`crates/vis-interp/src/interp/stmt.rs`、`VD-1150`、`ADR-094`、API/ABI 変更なし、`vis migrate` なし）：存在 `t0566` → RHS 評価 → int は `checked_add`（オーバーフロー/他型は `builtin::bin` フォールバック）→ charge → `kiem_ghi_duoc` → スロット書き込み + `ghi_ngoai` の順序を維持；VM 不変；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：showbench46 416→397 ms（−4.57%）、mapbench 22→19 ms（−13.64%）、opt-bench 23→23 ms（0.00%）、listbench47 107→108 ms（+0.93%、1 ms）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.62-len-0.63.md`](../vi/nang-cap-0.62-len-0.63.md)。

## 履歴: `v0.62.0`（2026-12-26 リリース）

10 進整数リテラルの高速経路（`parse_decimal_fast`、ASCII 数字 1..=18 桁、`u64` 累積、フォールバック `parse_int_lit` でエラー文同一）と `_` なし float リテラルの一時 `String` 割り当て廃止（`crates/vis-runtime/src/lit.rs`、`VD-1148`、`ADR-093`、API/ABI 変更なし、`vis migrate` なし）；interpreter/VM 共有；`unsafe` 0 件、新規依存なし。リリースバイナリ A/B（interp 21 ペア）：opt-bench 24→23 ms（−4.17%）、mapbench 24→22 ms（−8.33%）、listbench47 108→107 ms（−0.93%）、showbench46 429→427 ms（−0.47%）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.61-len-0.62.md`](../vi/nang-cap-0.61-len-0.62.md)。

## 履歴: `v0.61.0`（2026-12-26 リリース）

`HStmt::Assign` の `xs[i] = v`（`list[T]`/`map[K,V]`）を env に直接書き込み（`VD-1146`、`ADR-092`、API/ABI 変更なし、`vis migrate` なし）：index/RHS 評価と charge 後、`env.get_mut(id)` に `gan_chi_so` を 1 回直接適用（`cu` clone・`tach_o`/`ghi_o` なし）、`kiem_ghi_duoc`/`ghi_ngoai` と CoW 維持；VM 不変。リリースバイナリ A/B（interp 21 ペア）：listbench47 125→117 ms（−6.40%）、showbench46 446→422 ms（−5.38%）、opt-bench/mapbench 23→24 ms（+4.35%、1 ms 分解能）。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.60-len-0.61.md`](../vi/nang-cap-0.60-len-0.61.md)。

## 履歴: `v0.60.0`（2026-12-26 リリース）

`HExpr::Interp` の `String::with_capacity(parts.len()*8)` による O(1) 容量見積もり（`VD-1144`、`ADR-091`、API/ABI 変更なし、`vis migrate` なし）：毎回の `parts` 走査を廃止し 1 回の確保のまま；出力・順序・`show_into`・`ExprSpec`・trap 不変；VM 不変。リリースバイナリ A/B（interp 11 ペア）：showbench46 472→428 ms（−9.32%）、listbench47 116→117 ms（+0.86% レイアウトノイズ）、opt-bench/mapbench 0.00%。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.59-len-0.60.md`](../vi/nang-cap-0.59-len-0.60.md)。

## 履歴: `v0.59.0`（2026-12-26 リリース）

`HExpr::Bin` の `int` 比較（`Eq/Ne/Lt/Le/Gt/Ge` は `Bool` 直接）と非負 `%`（`checked_rem`）fast path（`VD-1142`、`ADR-090`、API/ABI 変更なし、`vis migrate` なし）；負数/0 は `builtin::bin` へフォールバックし trap 維持；VM 不変。リリースバイナリ A/B（interp 11 ペア）：listbench47 116→116 ms（0.00%）、showbench46 461→460 ms（−0.22%）、opt-bench 25→24 ms（−4.00%）、mapbench 25→23 ms（−8.00%）。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.58-len-0.59.md`](../vi/nang-cap-0.58-len-0.59.md)。

## 履歴: `v0.58.0`（2026-12-26 リリース）



`HExpr::Interp` の文字列補間バッファを `String::with_capacity` で事前確保（`VD-1140`、`ADR-089`、API/ABI 変更なし、`vis migrate` なし）：literal.len()+1 と補間ノードごと 6 バイトを見積もり；出力・評価順・`show_into`・trap 不変；VM 不変。リリースバイナリ A/B（interp 11 ペア）：listbench47 117→115 ms（−1.54%）、showbench46 473→462 ms（−2.33%）、opt-bench/mapbench 0.00%。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.57-len-0.58.md`](../vi/nang-cap-0.57-len-0.58.md)。

## 履歴: `v0.57.0`（2026-12-26 リリース）



`v0.57.0` は **アーキテクチャ & パフォーマンス（`worker_tick` の inline guard + `worker_tick_cham`）** リリース（`ST-1604`..`ST-1606`、`VD-1138`、`ADR-088`、API/ABI 変更なし、`vis migrate` なし）：`Interp::worker_tick` は `steps & 1023 != 0` で `None`、1024 境界のみ `worker_tick_cham` を呼ぶ；VM 不変。リリースバイナリ A/B（interp 11 ペア）：listbench47 130→128 ms（−1.54%）、showbench46 501→477 ms（−4.79%）、opt-bench 27→26 ms（−3.70%）、mapbench 25→25 ms（0.00%）。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.56-len-0.57.md`](../vi/nang-cap-0.56-len-0.57.md)。

## 履歴: `v0.56.0`（2026-12-26 リリース）



`v0.56.0` は **アーキテクチャ & パフォーマンス（`charge` 分割）** リリース（`ST-1601`..`ST-1603`、`VD-1136`、`ADR-087`、API/ABI 変更なし、`vis migrate` なし）：`charge` を inline fast-path + `charge_cham` に分割（`VD-1136`、`ADR-087`、API/ABI 変更なし、`vis migrate` なし）；VM 不変。リリースバイナリ A/B（interp 11 ペア）：listbench47 126→120 ms（−4.76%）、showbench46 546→511 ms（−6.41%）、opt-bench 31→29 ms（−6.45%）、mapbench 27→25 ms（−7.41%）。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.55-len-0.56.md`](../vi/nang-cap-0.55-len-0.56.md)。

## 履歴: `v0.55.0`（2026-12-26 リリース）

`v0.55.0` は **アーキテクチャ & パフォーマンス（予算オフ時の `charge` 省略）** リリース（`ST-1598`..`ST-1600`、`VD-1134`、`ADR-086`、API/ABI 変更なし、`vis migrate` なし）：`Interp` が構築時に `budget_on` を取得し、無効時は `charge` が即 `None`；VM 不変。リリースバイナリ A/B（interp 11 ペア）：`listbench47` 129→126 ms（−2.33%）、`showbench46` 532→518 ms（−2.63%）、`opt-bench`/`mapbench` 0.00%。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.54-len-0.55.md`](../vi/nang-cap-0.54-len-0.55.md)。

## 履歴: `v0.54.0`（2026-12-26 リリース）

`v0.54.0` は **アーキテクチャ & パフォーマンス（`x = x + rhs` fast-path）** リリース（`ST-1595`..`ST-1597`、`VD-1132`、`ADR-085`、API/ABI 変更なし、`vis migrate` なし）：`HStmt::Assign` の `x = x + rhs` fast-path、VM 不変。リリースバイナリ A/B（interp 11 ペア）：`listbench47` 134→128 ms（−4.48%）、`opt-bench` 29→28 ms（−3.45%）、`showbench46`/`mapbench` 0.00%。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.53-len-0.54.md`](../vi/nang-cap-0.53-len-0.54.md)。

## 履歴: `v0.53.0`（2026-12-26 リリース）

`v0.53.0` は **アーキテクチャ & パフォーマンス（単純 `var` 代入 fast-path + `#[inline]` value-ops）** リリース（`ST-1592`..`ST-1594`、`VD-1130`、`ADR-084`、API/ABI 変更なし、`vis migrate` なし）：`HStmt::Assign` の `Var(id)` `Set` fast-path、`#[inline]` `gan_chi_so`/`doc_chi_so`/`dat`/`chi_so`；VM 不変。リリースバイナリ A/B（interp 9 ペア）：`listbench47` 141→133 ms（−5.67%）、`opt-bench` 31→30 ms（−3.23%）、`showbench46` −3.31%（変動大のため主張せず）、`mapbench` 0.00%。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.52-len-0.53.md`](../vi/nang-cap-0.52-len-0.53.md)。

## 履歴: `v0.52.0`（2026-12-26 リリース）

`v0.52.0` は **アーキテクチャ & パフォーマンス（`int op int` fast-path）** リリース（`ST-1589`..`ST-1591`、`VD-1128`、`ADR-083`、API/ABI 変更なし、`vis migrate` なし）：`eval.rs` の `HExpr::Bin` の `_` 分岐が `(Int, Int)` の `Add`/`Sub`/`Mul` を `checked_*` で直接 `Value::Int` 返却、オーバーフロー/その他は `builtin::bin`；VM 不変。リリースバイナリ A/B（interp 5 ペア）：`listbench47` 150→139 ms（−7.33%）、`opt-bench` 31→30 ms（−3.23%）、`showbench46` −0.92%（未主張）、`mapbench` 0.00%。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.51-len-0.52.md`](../vi/nang-cap-0.51-len-0.52.md)。

## 履歴: `v0.51.0`（2026-12-26 リリース）

`v0.51.0` は **アーキテクチャ & パフォーマンス（`assign_depth` fast-path）** リリース（`ST-1586`..`ST-1588`、`VD-1126`、`ADR-082`、API/ABI 変更なし、`vis migrate` なし）：`xs[i] = v` の基底が `Var(id)` のとき `sym_ty[id]` が `List(el)`/`Map(_, v)` なら `dep = opt_depth_ty` を直接取得、それ以外は `assign_depth`；VM 不変。リリースバイナリ A/B（interp 5 ペア）：`listbench47` 167→152 ms（−8.98%）、`showbench46` −0.19%（ノイズ）、`opt-bench`/`mapbench` 0.00%。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.50-len-0.51.md`](../vi/nang-cap-0.50-len-0.51.md)。

## 履歴: `v0.50.0`（2026-12-26 リリース）

`v0.50.0` は **アーキテクチャ & パフォーマンス（interpreter 内部シンボル表の FNV ハッシュ）** リリース（`ST-1583`..`ST-1585`、`VD-1124`、`ADR-081`、API/ABI 変更なし、`vis migrate` なし）：`FnvMap`/`FnvSet`（`vis_core::value::Fnv`）；`fns`/`lam_params`/`consts`/`const_dang`/`tags`/`sym_ty`/`fn_rets`/`mutable`/`enum_tags`/`rec_ghi` と frame `mutable` を FNV に変更；VM 不変。リリースバイナリ A/B（interp 5 ペア）：`listbench47` 180→168 ms（−6.67%）、`opt-bench` 32→31 ms（−3.12%）、`mapbench` 28→27 ms（−3.57%）、`showbench46` はノイズ内。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.49-len-0.50.md`](../vi/nang-cap-0.49-len-0.50.md)。

## 履歴: `v0.49.0`（2026-12-26 リリース）

`v0.49.0` は **アーキテクチャ & パフォーマンス（interpreter ホットパス）** リリース（`ST-1580`..`ST-1582`、`VD-1122`、`ADR-080`、API/ABI 変更なし、`vis migrate` なし）：`vao_expr` は `steps & 1023 == 0` のときのみ `worker_tick` を呼ぶ；`HExpr::Index` は範囲内 `List`/`Bytes`/`Map` の高速経路、それ以外は `index_of` で trap を byte-exact 維持。リリースバイナリ A/B（interp 5 ペア）：`listbench47` 193→183 ms（−5.18%）、`showbench46` 584→545 ms（−6.68%）、`opt-bench` 35→32 ms（−8.57%）。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.48-len-0.49.md`](../vi/nang-cap-0.48-len-0.49.md)。

## 履歴: `v0.48.0`（2026-12-26 リリース）

`v0.48.0` は **アーキテクチャ & パフォーマンス（無効予算 fast-path）** リリース（`ST-1577`..`ST-1579`、`VD-1120`、`ADR-079`、API/ABI 変更なし、`vis migrate` なし）：`thread_local! BUDGET_ON: Cell<bool>` を `Budget.enabled` と同期；予算オフ時 `fee::charge` は `borrow_mut` なしで `None`；`fee::charge`/`Interp::charge` に `#[inline]`；有効予算/quota/trace 不変。リリースバイナリ A/B（interp 5 ペア、`--unlimited-budget`）：`listbench47` 220→189 ms（−14.09%）、`showbench46` 671→582 ms（−13.26%）、`opt-bench` 39→34 ms（−12.82%）、デフォルト予算はノイズ内で回帰なし。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.47-len-0.48.md`](../vi/nang-cap-0.47-len-0.48.md)。

## 履歴: `v0.47.0`（2026-12-26 リリース）

`v0.47.0` は **アーキテクチャ & パフォーマンス（interpreter `EnvMap` の FNV ハッシュ）** リリース（`ST-1574`..`ST-1576`、`VD-1118`、`ADR-078`、API/ABI 変更なし、`vis migrate` なし）：`EnvMap = HashMap<u32, Value, BuildHasherDefault<Fnv>>`、`Env = Rc<RefCell<EnvMap>>`、構築/GC/test 更新、VM 不変。リリースバイナリ A/B（interp 5 ペア）：`listbench47` 251→220 ms（−12.35%）、`listbench_orig` 24→21 ms（−12.50%）、`showbench46` 730→667 ms（−8.63%）、`jsonfloatbench46` 231→225 ms（−2.60%）、`opt-bench` 42→40 ms（−4.76%）。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.46-len-0.47.md`](../vi/nang-cap-0.46-len-0.47.md)。

## 履歴: `v0.46.0`（2026-12-26 リリース）

`v0.46.0` は **アーキテクチャ & パフォーマンス（`Show`/JSON フォーマット）** リリース（`ST-1571`..`ST-1573`、`VD-1116`、`ADR-077`、API/ABI 変更なし、`vis migrate` なし）：`Value::show_into` が char/float/size/duration/percent/bytes を `show_*_into` で直接書き込み；`json::float_json_into`/`Enc::so_float` が buffer へ直接書き込み；VM `fast_interp` は `show_char_into`/`show_into` を使用；Show/JSON は byte-identical。リリースバイナリ A/B（5 ペア）：`showbench` 500,000 回 VM 527→420 ms（−20.30%）、interp 811→726 ms（−10.48%）；`jsonfloatbench` 200,000 回 VM 173→147 ms（−15.03%）、interp 270→232 ms（−14.07%）。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.45-len-0.46.md`](../vi/nang-cap-0.45-len-0.46.md)。

## 履歴: `v0.45.0`（2026-12-26 リリース）

`v0.45.0` は **アーキテクチャ & パフォーマンス（文字列補間）** リリース（`ST-1568`..`ST-1570`、`VD-1114`、`ADR-076`、API/ABI 変更なし、`vis migrate` なし）：`Value::show_into` を公開；interpreter frame/sync 補間が buffer へ直接 `push_str`/`show_into`（`format!("{out}{piece}")`/一時 `v.show()` を廃止）；Show は byte-identical、VM `fast_interp` は不変。リリースバイナリ A/B（2,000,000 回 `"k{i}"`、`taskset -c 2`、`--interp --time --no-cache --unlimited-budget`、5 ペア）：median interp 567 → 530 ms（−6.53%）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.44-len-0.45.md`](../vi/nang-cap-0.44-len-0.45.md)。

## 履歴: `v0.44.0`（2026-12-26 リリース）

`v0.44.0` は **アーキテクチャ & パフォーマンス** リリース（`ST-1565`..`ST-1567`、`VD-1112`、`ADR-075`、API/ABI 変更なし、`vis migrate` なし）：`stream` の pull ホットパス（`stream_pull.rs`）をリファクタ — `pull_ops(host, src, ops, span)` が `split_last_mut` を使い、`enum Buoc` と各要素ごとの callback/`Rc` clone（`Map`/`Filter`/`FilterMap`/`TakeWhile`/`DropWhile`/`FlatMap`）を除去、遅延意味論/`ST-1409`/trap/reentry は不変。リリースバイナリ A/B（`streambench` 2000 回、`taskset -c 2`、5 交互ペア）：VM 847 → 819 ms（−3.31%）、interp 1894 → 1840 ms（−2.85%）、stdout 一致。`API-STD = 665/35` 不変。詳細は [`../vi/nang-cap-0.43-len-0.44.md`](../vi/nang-cap-0.43-len-0.44.md)。

## 履歴: `v0.43.0`（2026-12-26 リリース）

`v0.43.0` は **追加型**リリース（`ST-1562`..`ST-1564`、`VD-1110`、`ADR-074`、`vis migrate` なし）：`bytes` のチャンク 2 操作（`chunks_exact(data, size) -> list[bytes]` は `size <= 0` で関数名付き trap `VS0501`、空 ⇒ `[]`、`size > len` ⇒ `[]`、長さ `size` の連続チャンク `floor(len/size)` 個で末尾の余りを捨てる、Rust `slice::chunks_exact` 同様；`rchunks(data, size) -> list[bytes]` は `size <= 0` で `VS0501` trap、空 ⇒ `[]`、`size >= len` ⇒ `[data]`、右→左に分割し左端チャンクは短め可、Rust `slice::rchunks` 同様）を追加；`MAX_LIST_ELEMS` trap、バイト単位、バイナリ安全、新しい上限なし ⇒ `API-STD = 665/35`。詳細は [`../vi/nang-cap-0.42-len-0.43.md`](../vi/nang-cap-0.42-len-0.43.md)。

## 履歴: `v0.42.0`（2026-12-26 リリース）

`v0.42.0` は **追加型**リリース（`ST-1559`..`ST-1561`、`VD-1108`、`ADR-073`、`vis migrate` なし）：`bytes` の固定長チャンク/スライディング窓 2 操作（`chunks(data, size) -> list[bytes]` は `size <= 0` で関数名付き trap `VS0501`、空 ⇒ `[]`、`size >= len` ⇒ `[data]`、Rust `slice::chunks` 同様に最終チャンクは短め可；`windows(data, size) -> list[bytes]` は `size <= 0` で `VS0501` trap、`size > len` ⇒ `[]`、左→右に重なる窓、Rust `slice::windows` 同様）を追加；`MAX_LIST_ELEMS` trap、バイト単位、バイナリ安全、新しい上限なし ⇒ `API-STD = 663/35`。詳細は [`../vi/nang-cap-0.41-len-0.42.md`](../vi/nang-cap-0.41-len-0.42.md)。

## 履歴: `v0.41.0`（2026-12-26 リリース）

`v0.41.0` は **追加型**リリース（`ST-1556`..`ST-1558`、`VD-1106`、`ADR-072`、`vis migrate` なし）：`bytes` の接頭辞/接尾辞 4 操作（`remove_prefix`/`remove_suffix` はエラーなし、`strip_prefix`/`strip_suffix` は `bytes?`）を追加；バイト単位、バイナリ安全、新しい上限なし ⇒ `API-STD = 661/35`。詳細は [`../vi/nang-cap-0.40-len-0.41.md`](../vi/nang-cap-0.40-len-0.41.md)。

## 履歴: `v0.40.0`（2026-12-26 リリース）

`v0.40.0` は **追加型**リリース（`ST-1553`..`ST-1555`、`VD-1104`、`ADR-071`、`vis migrate` なし）：`bytes.is_empty`（空 ⇒ true）、`bytes.repeat(data, n)`（`n < 0` は trap `VS0501`、空データ ⇒ 任意の `n >= 0` で `b""`、合計 > `MAX_BYTES` 10^7 は trap、`str.repeat` と同じ規約）、`bytes.reverse`（バイト順反転、バイナリ安全）を追加；非チャネル、新しい上限なし ⇒ `API-STD = 657/35`。詳細は [`../vi/nang-cap-0.39-len-0.40.md`](../vi/nang-cap-0.39-len-0.40.md)。

## 履歴: `v0.39.0`（2026-12-25 リリース）

`v0.39.0` は **追加型**リリース（`ST-1550`..`ST-1552`、`VD-1102`、`ADR-070`、`vis migrate` なし）：`bytes` に ASCII 分類 6 述語（`is_ascii_hexdigit`/`is_ascii_lowercase`/`is_ascii_uppercase`/`is_ascii_control`/`is_ascii_graphic`/`is_ascii_punctuation`、非空かつ全バイトが該当群、Rust `u8::is_ascii_*`）を追加；バイナリ安全、非チャネル、新しい上限なし ⇒ `API-STD = 654/35`。詳細は [`../vi/nang-cap-0.38-len-0.39.md`](../vi/nang-cap-0.38-len-0.39.md)。

## 履歴: `v0.38.0`（2026-12-25 リリース）

`v0.38.0` は **追加型**リリース（`ST-1547`..`ST-1549`、`VD-1100`、`ADR-069`、`vis migrate` なし）：`bytes.is_ascii`（全バイト < 0x80、空 ⇒ true）、`bytes.is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace`（非空かつ全バイトが該当群；Rust `u8::is_ascii_*` 表どおり、whitespace は VT 0x0B を含まず `str.is_ascii*` と同じ規約）；バイナリ安全、非チャネル、新しい上限なし ⇒ `API-STD = 648/35`（`648 = 273 Result + 68 Option + 307 非チャネル`）。詳細は [`../vi/nang-cap-0.37-len-0.38.md`](../vi/nang-cap-0.37-len-0.38.md)。

## 履歴: `v0.37.0`（2026-12-25 リリース）

`v0.37.0` は **追加型**リリース（`ST-1544`..`ST-1546`、`VD-1098`、`ADR-068`、`vis migrate` なし）：`bytes.split_terminator(data, sep) -> list[bytes]` は左→右に重複しない一致で分割し、`data` が `sep` で終わる場合は末尾の空部分を除く（Rust `str::split_terminator` のバイト表どおり；`MAX_LIST_ELEMS` 超過は trap）；バイナリ安全、非チャネル、新しい上限なし ⇒ `API-STD = 643/35`（`643 = 273 Result + 68 Option + 302 非チャネル`）。詳細は [`../vi/nang-cap-0.36-len-0.37.md`](../vi/nang-cap-0.36-len-0.37.md)。

## 履歴: `v0.36.0`（2026-12-25 リリース）

`v0.36.0` は **追加型**リリース（`ST-1541`..`ST-1543`、`VD-1096`、`ADR-067`、`vis migrate` なし）：`bytes.split_inclusive(data, sep) -> list[bytes]` は左→右に重複しない一致で分割し、各部分の末尾に `sep` を保持（最後の残りを除く）、Rust `str::split_inclusive` のバイト表どおり（空 `sep`: `b"abc"` ⇒ `[b"", b"a", b"b", b"c"]`、`b""` ⇒ `[b""]`；`b"a,b,"`/`b","` ⇒ `[b"a,", b"b,"]`；空 `data` + 非空 `sep` ⇒ `[]`；`MAX_LIST_ELEMS` 超過は trap）；`0x00`/`0x80..=0xFF` を含むバイナリ安全、非チャネル、新しい上限なし ⇒ `API-STD = 642/35`（`642 = 273 Result + 68 Option + 301 非チャネル`）。詳細は [`../vi/nang-cap-0.35-len-0.36.md`](../vi/nang-cap-0.35-len-0.36.md)。

## 履歴: `v0.35.0`（2026-12-25 リリース）

`v0.35.0` は **追加型**リリース（`ST-1538`..`ST-1540`、`VD-1094`、`ADR-066`、`vis migrate` なし）：`bytes.rsplitn(data, sep, n) -> list[bytes]` は右→左に最大 `n` 部分へ分割し、右→左の順で返す（Rust `str::rsplitn` のバイト表；空 `sep` は Rust の表どおりで最大 `len(data)+2` 部分；`n < 0` ⇒ `VS0501` 関名付き trap、`n=0` ⇒ `[]`、`n=1` ⇒ `[data]`、`MAX_LIST_ELEMS` 超過は trap）；`0x00`/`0x80..=0xFF` を含むバイナリ安全、非チャネル、新しい上限なし ⇒ `API-STD = 641/35`（`641 = 273 Result + 68 Option + 300 非チャネル`）。詳細は [`../vi/nang-cap-0.34-len-0.35.md`](../vi/nang-cap-0.34-len-0.35.md)。

## 履歴: `v0.34.0`（2026-12-25 リリース）

`v0.34.0` は **追加型**リリース（`ST-1535`..`ST-1537`、`VD-1092`、`ADR-065`、`vis migrate` なし）：`bytes.count_ignore_ascii_case(data, needle) -> int` は `eq_ignore_ascii_case` で左右に重複しない出現回数を数える（ASCII `A-Z`/`a-z` を折りたたみ、その他のバイトは `0x00`/`0x80..=0xFF` を含め完全一致；空 `needle` ⇒ `data.len() + 1`、`b""` ⇒ `1`；不一致/長すぎ ⇒ `0`）；割り当てなし、非チャネル、新しい上限なし、バイナリ安全 ⇒ `API-STD = 640/35`（`640 = 273 Result + 68 Option + 299 非チャネル`）。詳細は [`../vi/nang-cap-0.33-len-0.34.md`](../vi/nang-cap-0.33-len-0.34.md)。

## 履歴: `v0.33.0`（2026-12-25 リリース）

`v0.33.0` は **追加型**リリース（`ST-1532`..`ST-1534`、`VD-1090`、`ADR-064`、`vis migrate` なし）：`bytes.find_ignore_ascii_case(data, needle) -> int?` は ASCII 大文字小文字を無視した最初のバイト位置を返し（空 needle ⇒ `Some(0)`、長すぎ/不一致 ⇒ `None`）、`bytes.contains_ignore_ascii_case(data, needle) -> bool` は一致の有無を返す（空 needle ⇒ `true`）；割り当てなし、`0x00`/`0x80..=0xFF` を含むバイナリ安全、新しい上限なし ⇒ `API-STD = 639/35`（`639 = 273 Result + 68 Option + 298 非チャネル`）。詳細は [`../vi/nang-cap-0.32-len-0.33.md`](../vi/nang-cap-0.32-len-0.33.md)。

## 履歴: `v0.32.0`（2026-12-25 リリース）

`v0.32.0` は **追加型**リリース（`ST-1529`..`ST-1531`、`VD-1088`、`ADR-063`、`vis migrate` なし）：`bytes.starts_with_ignore_ascii_case(data, prefix) -> bool` と `bytes.ends_with_ignore_ascii_case(data, suffix) -> bool` は ASCII 大文字小文字を無視して先頭/末尾を比較（`A-Z`/`a-z` を折りたたみ、その他は `0x00`/`0x80..=0xFF` を含め完全一致、空 prefix/suffix ⇒ `true`）；線形、割り当てなし、非チャネル、新しい上限なし ⇒ `API-STD = 637/35`（`637 = 273 Result + 67 Option + 297 非チャネル`）。詳細は [`../vi/nang-cap-0.31-len-0.32.md`](../vi/nang-cap-0.31-len-0.32.md)。

## 履歴: `v0.31.0`（2026-12-25 リリース）

`v0.31.0` は **追加型**リリース（`ST-1526`..`ST-1528`、`VD-1086`、`ADR-062`、`vis migrate` なし）：`bytes.eq_ignore_ascii_case(a, b) -> bool` は ASCII 大文字小文字を無視して比較（同じ長さ、A-Z/a-z を折りたたみ、その他は `0x00`/`0x80..=0xFF` を含め完全一致）、`bytes.to_ascii_lowercase(data) -> bytes`（`A-Z`→`a-z`）、`bytes.to_ascii_uppercase(data) -> bytes`（`a-z`→`A-Z`）；ASCII 文字のみ変換、線形、非チャネル、新しい上限なし ⇒ `API-STD = 635/35`（`635 = 273 Result + 67 Option + 295 非チャネル`）。詳細は [`../vi/nang-cap-0.30-len-0.31.md`](../vi/nang-cap-0.30-len-0.31.md)。

## 履歴: `v0.30.0`（2026-12-25 リリース）

`v0.30.0` は **追加型**リリース（`ST-1523`..`ST-1525`、`VD-1084`、`ADR-061`、`vis migrate` なし）：`bytes.splitn(data, sep, n) -> list[bytes]` は最大 `n` 部分に分割（最終部分は未使用の区切り文字を含む残りを保持、`sep` 空は Rust `str::splitn` のバイト表に従う、`n=0` ⇒ `[]`、`n=1` ⇒ `[data]`）、`bytes.replace_n(data, old, new, n) -> bytes` は左から最大 `n` 個の非重複一致を置換（`old` 空は Rust `replacen` のバイト表に従う、`n=0` ⇒ コピー）；`n < 0` は関数名付き `VS0501` trap；バイナリ安全、上限 `MAX_LIST_ELEMS`/`MAX_BYTES` ⇒ `API-STD = 632/35`（`632 = 273 Result + 67 Option + 292 非チャネル`）。詳細は [`../vi/nang-cap-0.29-len-0.30.md`](../vi/nang-cap-0.29-len-0.30.md)。

## 履歴: `v0.29.0`（2026-12-25 リリース）

`v0.29.0` は **追加型**リリース（`ST-1520`..`ST-1522`、`VD-1082`、`ADR-060`、`vis migrate` なし）：`bytes.trim_ascii`/`bytes.trim_ascii_start`/`bytes.trim_ascii_end` は Rust `u8::is_ascii_whitespace` の ASCII 空白（space/TAB/LF/FF/CR；VT 0x0B・NUL・0x85・0xA0・0x80 以上は除く）を両端/先頭/末尾から除去；線形、バイナリ安全、非チャネル、新しいリソース上限なし ⇒ `API-STD = 630/35`（`630 = 273 Result + 67 Option + 290 非チャネル`）。詳細は [`../vi/nang-cap-0.28-len-0.29.md`](../vi/nang-cap-0.28-len-0.29.md)。

## 履歴: `v0.28.0`（2026-12-25 リリース）

`v0.28.0` は **追加型**リリース（`ST-1517`..`ST-1519`、`VD-1080`、`ADR-059`、`vis migrate` なし）：`bytes.trim_start_matches`/`bytes.trim_end_matches(bytes, bytes) -> bytes` は開始/終了で `pattern` の繰り返しを除去（空 pattern ⇒ 元の `data`；不一致/長すぎる ⇒ 元の `data`；全一致 ⇒ `b""`）、`bytes.trim_matches(bytes, bytes) -> bytes` は先頭を除去してから残りの末尾を除去（交差なし：`b"aaa"`/`b"aa"` ⇒ `b"a"`、`b"ababa"`/`b"aba"` ⇒ `b"ba"`）；すべて線形、`0x00`/`0xFF` を含むバイナリ安全、新しいリソース上限なし ⇒ `API-STD = 627/35`（`627 = 273 Result + 67 Option + 287 非チャネル`）。詳細は [`../vi/nang-cap-0.27-len-0.28.md`](../vi/nang-cap-0.27-len-0.28.md)。

## 履歴: `v0.27.0`（2026-12-25 リリース）

`v0.27.0` は **追加型**リリース（`ST-1514`..`ST-1516`、`VD-1078`、`ADR-058`、`vis migrate` なし）：`bytes.last_index_of(bytes, bytes) -> int?` は `needle` の最後のバイトオフセット（空の needle ⇒ `Some(data.len())`；重複可 `b"aaaa"`/`b"aa"` ⇒ `Some(2)`；不一致/長すぎる needle ⇒ `None`）、`bytes.contains(bytes, bytes) -> bool` は部分バイト列の包含判定（空の needle ⇒ `true`）、`bytes.count(bytes, bytes) -> int` は左→右の非重複一致数を返す（空の needle ⇒ `data.len() + 1`、`b""`/`b""` ⇒ `1`）；3 関数とも割り当てなし・線形・`0x00`/`0xFF` を含むバイナリ安全 ⇒ `API-STD = 624/35`（`624 = 273 Result + 67 Option + 284 非チャネル`）。詳細は [`../vi/nang-cap-0.26-len-0.27.md`](../vi/nang-cap-0.26-len-0.27.md)。

## 履歴: `v0.26.0`（2026-12-25 リリース）

`v0.26.0` は **追加型**リリース（`ST-1511`..`ST-1513`、`VD-1076`、`ADR-057`、`vis migrate` なし）：`bytes.trim(bytes, bytes) -> bytes` は `data` の両端から `cutset` のバイト集合に含まれるバイトをすべて除去（空の cutset ⇒ 元の `data`、全バイトが集合に含まれる ⇒ `b""`、`0x00`/`0xFF` を含むバイナリ対応）；`bytes.trim_start`/`bytes.trim_end` は先頭/末尾のみ除去；3 関数とも非チャネル、256 エントリ表による線形時間、新しいリソース上限なし ⇒ `API-STD = 621/35`（`621 = 273 Result + 66 Option + 282 非チャネル`）。詳細は [`../vi/nang-cap-0.25-len-0.26.md`](../vi/nang-cap-0.25-len-0.26.md)。

## 履歴: `v0.25.0`（2026-12-25 リリース）

`v0.25.0` は **追加型**リリース（`ST-1508`..`ST-1510`、`VD-1074`、`ADR-056`、`vis migrate` なし）：`bytes.rsplit(bytes, bytes) -> list[bytes]` は右→左に分割し逆順で返す（空の区切りを含め Rust `rsplit` 規約；`MAX_LIST_ELEMS` 超過はリソーストラップ）；`bytes.replace_first`/`bytes.replace_last(bytes, bytes, bytes) -> bytes` は最初/最後の非重複一致を置換（空の old は先頭挿入/末尾追加；`MAX_BYTES` 超過はリソーストラップ）⇒ `API-STD = 618/35`（`618 = 273 Result + 66 Option + 279 非チャネル`）。詳細は [`../vi/nang-cap-0.24-len-0.25.md`](../vi/nang-cap-0.24-len-0.25.md)。

## 履歴: `v0.24.0`（2026-12-25 リリース）

## 履歴: `v0.24.0`（2026-12-25 リリース）

`v0.24.0` は **追加型**リリース（`ST-1505`..`ST-1507`、`VD-1072`、`ADR-055`、`vis migrate` なし）：`bytes.join(list[bytes], bytes) -> bytes` は区切りで連結（空リスト ⇒ `b""`、1 要素 ⇒ コピー、`MAX_BYTES` 超過 ⇒ `concat` 同様のリソーストラップ）；`bytes.split_once(bytes, bytes) -> list[bytes]?` と `bytes.rsplit_once(bytes, bytes) -> list[bytes]?` は最初/最後の非重複一致で `Some([prefix, suffix])` または `None` に分割（空の区切りは Rust の `split_once`/`rsplit_once` に従う）⇒ `API-STD = 615/35`（`615 = 273 Result + 66 Option + 276 非チャネル`）。詳細は [`../vi/nang-cap-0.23-len-0.24.md`](../vi/nang-cap-0.23-len-0.24.md)。

## 履歴: `v0.23.0`（2026-12-25 リリース）

## 履歴: `v0.23.0`（2026-12-25 リリース）

`v0.23.0` は **追加型**リリース（`ST-1502`..`ST-1504`、`VD-1070`、`ADR-054`、`vis migrate` なし）：`bytes.split(bytes, bytes) -> list[bytes]` と `bytes.replace(bytes, bytes, bytes) -> bytes` は `bytes` に直接バイナリ分割・置換を追加（左から右へ非重複、空断片を保持、空の区切りは 1 バイトずつ、空の old は各バイト境界に new を挿入、`MAX_LIST_ELEMS`/`MAX_BYTES` の上限超過は `concat` と同様にトラップ）⇒ `API-STD = 612/35`（`612 = 273 Result + 64 Option + 275 非チャネル`）。詳細は [`../vi/nang-cap-0.22-len-0.23.md`](../vi/nang-cap-0.22-len-0.23.md)。

## 履歴: `v0.22.0`（2026-12-25 リリース）

`v0.22.0` は **追加型**リリース（`ST-1499`..`ST-1501`、`VD-1068`、`ADR-053`、`vis migrate` なし）：`base64.encode_url_str(str) -> str` と `base64.decode_url_str(str) -> Result[str, Error]` は URL-safe RFC 4648 §5（padding なし）を `str` に直接追加（UTF-8 bytes）。デコードは `decode_url` と同じ規則・エラーに続いて厳密 UTF-8 検証（不正 UTF-8 はデータ `Err(Error)`）⇒ `API-STD = 610/35`（`610 = 273 Result + 64 Option + 273 非チャネル`）。詳細は [`../vi/nang-cap-0.21-len-0.22.md`](../vi/nang-cap-0.21-len-0.22.md)。

## 履歴: `v0.21.0`（2026-12-25 リリース）

`v0.21.0` は **追加型**リリース（`ST-1496`..`ST-1498`、`VD-1066`、`ADR-052`、`vis migrate` なし）：`compress.gzip_encode_level(bytes, int) -> Result[bytes, Error]`、`compress.zlib_encode_level(bytes, int) -> Result[bytes, Error]`、`compress.deflate_encode_level(bytes, int) -> Result[bytes, Error]` は 0..=9 の圧縮レベルを選べる（0 は無圧縮、9 は最大、6 は既存 `*_encode` 既定と一致）。範囲外は panic せずデータ `Err(Error)` `"mức nén phải trong 0..=9"` ⇒ `API-STD = 608/35`（`608 = 272 Result + 64 Option + 272 非チャネル`）。詳細は [`../vi/nang-cap-0.20-len-0.21.md`](../vi/nang-cap-0.20-len-0.21.md)。

## 履歴: `v0.20.0`（2026-12-25 リリース）

`v0.20.0` は **追加型**リリース（`ST-1493`..`ST-1495`、`VD-1064`、`ADR-051`、`vis migrate` なし）：`compress.deflate_encode(bytes) -> Result[bytes, Error]` と `compress.deflate_decode(bytes) -> Result[bytes, Error]` は生 DEFLATE（RFC 1951、zlib/gzip ヘッダーなし、チェックサムなし）を `flate2` の `DeflateEncoder`/`DeflateDecoder`（`Compression::default`）で扱い、展開出力は **64 MiB**（`COMPRESS_MAX_OUTPUT_BYTES`）に制限。破損データや上限超過は panic せず `Err(Error)`、gzip/zlib/deflate の形式は自動判別しない ⇒ `API-STD = 605/35`（`605 = 269 Result + 64 Option + 272 非チャネル`）。詳細は [`../vi/nang-cap-0.19-len-0.20.md`](../vi/nang-cap-0.19-len-0.20.md)。

## 履歴: `v0.19.0`（2026-12-25 リリース）

`v0.19.0` は **追加型**リリース（`ST-1489`..`ST-1492`、`VD-1062`、`ADR-050`、`vis migrate` なし）：`base64.encode_url_bytes(bytes) -> str` と `base64.decode_url_bytes(str) -> Result[bytes, Error]`（RFC 4648 §5 URL-safe、padding なし、`decode_url` と同等のエラー）⇒ `API-STD = 603/35`（`603 = 267 Result + 64 Option + 272 非チャネル`）。エンコード最適化は `Vec<u8>`/`from_utf8` と 256 バイト表を利用（base64 encode A/B 約 −35%/−39%、hex encode+decode 約 −20%/−9%）、出力・エラー位置は不変。詳細は [`../vi/nang-cap-0.18-len-0.19.md`](../vi/nang-cap-0.18-len-0.19.md)。

## 履歴: `v0.18.0`（2026-12-25 リリース）

`v0.18.0` は **追加型**リリース（`ST-1485`..`ST-1488`、`VD-1060`、`ADR-049`、`vis migrate` なし）：`http.get_resp_bytes`/`http.get_resp_bytes_timeout` はバイナリ GET で、全 HTTP ステータスに `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` を返す（リダイレクトなし、2xx gzip、cookie jar、H1/H2 sync + async reactor、cap fail-closed）⇒ `API-STD = 601/35`（`601 = 266 Result + 64 Option + 271 非チャネル`）。`base64` デコードは 256 バイト表参照に最適化（padding/末尾ビットの規則・エラーは同一；16 KB × 1000 の A/B：interp 89→21 ms、VM 85→20 ms、約 −76%）。詳細は [`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md)。

## 履歴: `v0.17.0`（2026-12-25 リリース）

`v0.17.0` は **追加型**リリース（`ST-1482`..`ST-1484`、`VD-1058`、`vis migrate` なし）：`http.request_bytes`/`http.request_bytes_timeout` はバイナリ `bytes` リクエスト体（8 MiB 上限）を受け取り、全 HTTP ステータスで `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` を返す（リダイレクトなし、H1/H2 sync + async reactor `DayDuBytes`、cap fail-closed）；`API-STD = 599/35`（`599 = 264 Result + 64 Option + 271 非チャネル`）。非目標：`request_bytes` のリダイレクト/ストリーミング体、バイナリ multipart、`get_bytes*` GET のみ、TLS/HTTP2 サーバー、`Future`/`Iterator`/`Decimal`/`@json`/`@cfg`、labeled break、std named/default 引数、coherence/orphan、プラグイン bytes streaming、DAP/coverage、ViShell job control；soak 24h 未実施。詳細は [`../vi/nang-cap-0.16-len-0.17.md`](../vi/nang-cap-0.16-len-0.17.md)。

## 履歴: `v0.16.0`（2026-12-25 リリース）

履歴 `v0.16.0` は **追加型**リリース（`ST-1449`..`ST-1479`、`VD-1056`、`vis migrate` なし）：`http.get_bytes`/`http.get_bytes_timeout` はバイナリ GET（生バイト、リダイレクト最大 5、cookie jar、gzip、8 MiB 上限、sync + async reactor）；`http.parse_multipart` は UTF-8 テキスト解析（RFC 2046 boundary、`filename*` RFC 5987、obs-fold、ヘッダー CTL 拒否）；`stream.fold` VM、`json.get_path*`、`toml.decode`、`toml.encode` の性能改善；INI ラウンドトリップ修正 2 件；`vis lint --fix` の L003 単一行削除；`vis-state-check` の固定定数検査。非目標：バイナリ multipart、`get_bytes*` の status/headers、TLS/HTTP2 サーバー、`Future`/`Iterator`/`Decimal`/`@json`/`@cfg`、labeled break、std named/default 引数、coherence/orphan、プラグイン bytes streaming、DAP/coverage、ViShell job control；soak 24h 未実施。詳細は [`../vi/nang-cap-0.15-len-0.16.md`](../vi/nang-cap-0.15-len-0.16.md)。


## `v0.14.0` の新規追加（2026-12-19 リリース）

`v0.14.0` は **追加型**リリース（`ST-1393`、`VD-1010`/`VD-1011`）で、一級の時刻型・IANA/DST タイムゾーン・TOML local date-time に注力した。既存 API の削除・変更はない（`API-STD` は 502 から **34 モジュール 565 関数**へ拡張、`565 = 248 Result + 64 Option + 253 非チャネル`、`API-CODES` は 59 のまま）。

- **7 つの一級組み込み型**（`Value::Time(Rc<TimeValue>)`、`Value` は 32B のまま）：`Instant`（UTC エポック ms）、`DateTime`（instant + 固定オフセット ±23:59）、`TimeZone`（`Utc`/固定オフセット/IANA 名）、`ZonedDateTime`（instant + `TimeZone` + 現在オフセット）、`PlainDate`、`PlainTime`、`PlainDateTime`（タイムゾーンなしの暦日時）。ms 精度、先発グレゴリオ暦 `0000..=9999`、`==`/`!=`、`cmp`/`hash`、`show`/`str`（正規化形式）、ワーカー送信用 `SendValue::Time`。型の誤りは静的エラー `VS0412`。`PlainDateTime.epoch_ms()`/`from_ms()` は暦時刻を UTC とみなす。`DateTime` は `-00:00` の符号を保持しない。
- **`std/time` に 63 関数追加**（22 → 85）：`Instant` 6、`DateTime` 10、`TimeZone` 6、`ZonedDateTime` 13、`PlainDate` 9、`PlainTime` 8、`PlainDateTime` 11。`time_method_alias` による短いメソッド糖衣（`d.format()`、`i.epoch_ms()`、`zdt.format()`、`pd.add_days(1)`、`p.in_zone(z, "reject")` など）は型検査と実行時で一致し、`time.*` の完全呼び出しも従来どおり使える。
- **DST gap/fold の明示ポリシー**：`zoned_from_plain(pdt, zone, policy)`（および `pdt.in_zone(zone, policy)`）は `reject|earlier|later|compatible` を取る。**gap**（春先に存在しない現地時刻）：`reject` ⇒ `Err`、`earlier` = 最も早い instant、`later`/`compatible` = 最も遅い instant。**fold**（秋の重複時刻）：`reject` ⇒ `Err`、`earlier`/`compatible` = 最も早い instant、`later` = 最も遅い instant。`zoned_start_of_day` は `compatible` を使う。
- **IANA tzdb プロバイダ**：`/usr/share/zoneinfo` を優先し、`VIS_TZDIR` 次いで `TZDIR`（絶対パス）で上書き、TZif v1–v4 検証、スレッド別キャッシュ 32 件。ネイティブ対象ではシステムプロバイダが欠落/失敗したときに **33 の一般的な IANA ゾーンの内蔵フォールバック**を使う（Windows/最小構成向け）。WASM には表を同梱しない（gzip 1.90 MiB 予算、1.80 MiB 超で警告。`ST-1403` 現在 1,335,798 B）：UTC・固定オフセット・`VIS_TZDIR` を使う。tzdb 不在 ⇒ `Err`。
- **TOML local date/time/local date-time**：`std/toml` は local date-time（`1979-05-27T07:32:00`、空白は `T` に正規化）、local date（`1979-05-27`）、local time（`07:32:00`）を `Json.Str` の正規化文字列として decode/encode し、小数部は最大 9 桁保持。妥当な日時文字列は引用符なしで encode する。

**`v0.14.0` の正直な制限**：Temporal 全体ではない（7 型のみ、ms、年 `0000..=9999`、グレゴリオ暦のみ、新型のカスタム書式なし）；`PlainDateTime.epoch_ms()`/`from_ms()` は暦時刻を UTC とみなす；`DateTime` は `-00:00` を保持しない；TZif パーサはサブセットのまま（POSIX TZ footer は基本のみ）；内蔵フォールバックはネイティブの 33 ゾーンのみ；WASM で tzdb なしは `Err`；`sleep_ms` は同期のまま。`KE-HOACH-0.14.0.md` の広範な硬化/並行/HTTP/プラグイン実行時項目は本リリースに含まれない；soak 24h/fuzz 8h は未実施；`1.0.0` タグなし。詳細は [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md)。

- **履歴: `v0.15.0`/`v0.16.0` までの追加（`ST-1418`、0.15-2B）**: `std/sync` に 14 関数 — `AtomicInt`/`AtomicBool`（`new/load/store/add/sub/swap/cas`、`Ordering::SeqCst`、`store` は旧値を返す）と closure-scoped `Mutex`/`RwLock`/`Once`/`WaitGroup`/`Semaphore`（`mutex_new`/`mutex_with`、`rwlock_new`/`rwlock_read`/`rwlock_write`、`once_new`/`once_with`、`waitgroup_add`/`waitgroup_done`/`waitgroup_wait`、`semaphore_new`/`semaphore_available`/`semaphore_with`、trap でも RAII で解除、非 poison、同一スレッド再入は `Err`、callback の `Pending` は trap、`once_with` のエラーは再試行用にリセット、semaphore は permit を RAII 返却し有限 timeout、`ST-1429` で 32 バイトキーの BLAKE3 keyed `crypto.blake3_keyed`/`blake3_keyed_bytes` を追加）。`v0.16.0`: **35 モジュール 597 関数**（`597 = 262 Result + 64 Option + 271 非チャネル`。`ST-1433` で `http.sse(stream[str]) -> HttpResp` を追加（chunked `text/event-stream`、イベントごとに遅延書き込み、`HEAD` はストリームを引かない）。`ST-1449` で `http.parse_multipart(content_type, body) -> Result[list[map[str, str]], Error]` を追加（RFC 2046 boundary + `Content-Disposition` form-data、テキスト部分のみ、64 KiB ヘッダー/部分・100 ヘッダー/部分・1024 部分・64 パラメータ/ヘッダー・8 MiB body 上限。`ST-1461` で `filename*` RFC 5987 UTF-8（`filename` より優先）と obs-fold 折り返しに対応、バイナリ部分は未対応）、`ST-1452` で `http.get_bytes`/`http.get_bytes_timeout` を追加（生 `bytes`、2xx のみ、リダイレクト最大 5、gzip、8 MiB 上限、frame async でも共通 reactor state machine で動作）。`ST-1482`で `http.request_bytes`/`http.request_bytes_timeout` を追加（バイナリ request body、`Result[HttpRespBytes, Error]` の map `{status, headers, body: bytes}` を全 HTTP ステータスで返す、リダイレクトなし、H1/H2 sync + async reactor）⇒ **599 関数 / 35 モジュール**（`599 = 264 Result + 64 Option + 271 非チャネル`）。制限: `Mutex[T]`/`try_with` は未実装。

## 履歴：`v0.13.0` の新規追加（2026-12-19 リリース）

- **`std/text`**（4 関数）：`text.normalize(s, form)` は完全な Unicode 正規化（NFC/NFD/NFKC/NFKD、不正な形式は `Err(Error)`）、`text.casefold(s)` は完全な Unicode CaseFolding の**近似**（Unicode の小文字化に `ß`/`ẞ` → `ss`、`ς` → `σ` を加える。`ﬁ`/`ﬀ` などの合字や稀な互換クラスは統合しない）、`text.graphemes(s)` は UAX #29 の**近似**分割（結合文字、異体字セレクタ、絵文字修飾子/タグ、ZWJ、地域指示子フラグ対、CRLF。Hangul jamo、Indic conjunct の並べ替え、特殊な keycap、GB9c などは標準より多くのクラスタに分割され得る既知の制限あり）、`text.word_count(s)` は形態論辞書や単語分割規則を使わず Unicode 空白区切りの語数を数える。
- **`std/compress`**（9 関数）：`compress.gzip_encode`/`gzip_decode`（RFC 1952、復号は `MultiGzDecoder` で連結された複数 gzip メンバーを受け付ける）、`compress.zlib_encode`/`zlib_decode`（RFC 1950）、`compress.deflate_encode`/`deflate_decode`（生 DEFLATE RFC 1951、`v0.20.0` 以降）、`v0.21.0` 以降は `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level`（レベル 0..=9、範囲外 ⇒ `Err(Error)`）が `bytes` を扱う。展開出力は zip 爆弾対策として **64 MiB**（`COMPRESS_MAX_OUTPUT_BYTES`）に制限され、破損データまたは上限超過は panic せず `Err(Error)` を返す。
- **`std/coll`**（5 関数）：`coll.sorted_insert(xs, item)`、`coll.sorted_remove(xs, item)`、`coll.merge_sorted(a, b)` は `Result[list[T], Error]` を返す（未整列のリスト、`NaN`、比較不能な値、要素数上限超過は `Err(Error)`。`merge_sorted` は安定で同値は `a` から先に取る）。`coll.rotate_left(xs, n)`/`coll.rotate_right(xs, n)` は `list[T]` を返す（長さの剰余で回転、負の `n` は逆方向、空は `[]`、panic しない）。
- **`std/testing`**（6 関数）：`testing.assert_eq`、`assert_ne`、`assert_true`、`assert_false`、`assert_ok`、`assert_err` は `Result[(), Error]` を返す（成功は `Ok(())`、失敗はデータ `Err(Error)` で **panic/trap しない**。メッセージは深さ・長さの上限付きでコンパクトに整形）。
- **`std/shell`**（6 関数、シェルを実行しない純粋関数）：`shell.quote_posix`、`quote_windows`、`join_posix`、`join_windows`、`split_posix`、`split_windows` はすべて `Result[..., Error]` を返し、NUL は `Err`。POSIX quote は安全文字 `[A-Za-z0-9_@%+=:,./-]`、Windows quote は `CommandLineToArgvW`/MSVCRT 準拠（`cmd.exe` のエスケープではない）。`split_posix` は展開・コマンド置換・行継続・glob・`~` を扱わない。`split_windows` は空白/タブのみ分割。
- **履歴：既存モジュールの `v0.13.0` 追加**：`std/time` に `parse_rfc3339`、`format_rfc3339`、`format_rfc3339_offset`、`add_ms`、`start_of_day`、`now_rfc3339`（オフセット必須 `Z`/`±HH:MM` 最大 ±23:59、小数秒は ms に切り捨て、年 `0000..=9999`）および IANA/DST `zone_offset`/`format_rfc3339_zone`（下記）。`std/net` に `udp_bind`、`udp_local_addr`、`udp_send_to`、`udp_recv_from`、`udp_close`、`resolve`（UDP ハンドル `U<n>`、`max_bytes` は 1..=65507、`timeout_ms = 0` はブロック、非 UTF-8 は `Err`。`cap[Net]` は bind/send/resolve に適用）。`std/crypto` に `blake3(str) -> str` と `blake3_bytes(list[int]) -> Result[str, Error]`（32 バイト hex、純粋 Rust。keyed/derive/XOF/SIMD は未対応）。`std/toml` は RFC 3339 の offset date-time を正規化文字列として decode/encode（local date/time/local date-time は未対応）。
- **`std/time` の IANA タイムゾーン/DST**（2 関数、`ST-1385`）：`time.zone_offset(ms, tz) -> Result[int, Error]` は UTC 時点 `ms` のオフセットを**分**で返し（`Asia/Tokyo` 540、`America/New_York` 冬 -300/夏 -240、`UTC`/`utc`=0）、`time.format_rfc3339_zone(ms, tz) -> Result[str, Error]` は `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM` を出力する（UTC は `+00:00`、`Z` は出力しない。日付・閏年を正しく処理し `0000..=9999` 外は `Err`）。Provider は `/usr/share/zoneinfo` または `VIS_TZDIR`/`TZDIR`（絶対パス必須）から TZif v1–v4 を読み、64-bit ブロック優先、traversal/symlink/>1 MiB を拒否、スレッドごと最大 32 件キャッシュ。tzdb なし/Windows/WASI ⇒ `Err`、`UTC`/`utc` は常に動作、`--interp`≡VM。POSIX TZ footer は基本のみ（未対応 footer は最後の transition/type 0 にフォールバック、最初の transition 前は type 0、LMT の端数秒は分に切り捨て）。当時（`v0.13.0` 時点）は一級の `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime` 型はまだなく、`std/toml` の local date/time も未対応だった（`v0.14.0` で追加、履歴）。
- **遅延 `stream[T]` adapter**（`ST-1386`・`ST-1415`、合計 **22** メソッド）：遅延 `flat_map(fn(T) -> list[U] | stream[U])`（ネスト stream は遅延フラット化、`ST-1423`）、`take_while(fn(T) -> bool)`、`drop_while(fn(T) -> bool)`、`enumerate()`（`list.enumerate` 同様の `tuple[int, T]` ペア）、`chain(stream|list)`、`zip(stream|list)`；消費 `fold(init, fn(acc, x))`、`any(fn)`、`all(fn)`、`find(fn) -> T?`、`last() -> T?`、`nth(int) -> T?`、`try_collect() -> Result[list[T], E]`、`try_for_each(fn(T) -> ()) -> Result[(), E]`（`stream[Result[T,E]]` の `Err` で早期停止しそれ以上引かない）。型検査は callback/arity/型を確認（`VS0412`/`VS0401`）、interp≡VM、GC は新 op を処理、`Value` は 32B 維持。制限：`Iterator[T]` trait/`Iterable`/`.lazy()`/`for await` 未実装；`try_*` は要素の `Err` のみ捕捉（ソースエラーは trap のまま）；`ST-1409` 以降、`zip` は List/Set/Range パイプラインの残り長を推定して短い側を先に引くため、推定できる場合は長い側から余分に引かない（推定できない場合は依然として 1 要素余分に引く場合がある）。
- **`Default`/`Ord`/`Hash` derives**（`ST-1388`）：具象および generic の `type`/`enum` が `derives Default, Ord, Hash` を受け付ける。`T.default()`/`T.default[int]()` は既定値を作成（primitive 0/false/""/…、空コンテナ、`None`、`Result` は `Ok(default T)` 優先、record は全フィールド、enum は構築可能な最初の variant；`#[default]` はなし、入れ子 generic の instantiation は深く検査しない）。`Ord` は `cmp(self, other) -> int`（-1/0/1、フィールド/variant 宣言順の辞書式、list/set/map/Option/Result/record/enum の入れ子対応）、`Hash` は `hash(self) -> int`（FNV-1a 64-bit、非負 63-bit int、set/map は挿入順非依存）。汎用 `x.cmp(y)`/`x.hash()` と bound `[T: Ord]`/`[T: Hash]`、ユーザー `impl` が優先。`float`/`fn`/不適切な型は `Ord`/`Hash` で `VS0403`（`t0628`/`t0629`）、`Default` は `t0630`/`t0631`（`t0627` は `cap[Env] @` 用で derive ではない）；未知 derive は拒否。
- **Profiler subset**（`ST-1390`）：`vis run --profile <file>`/`--profile=<file>` は実行後に 1 行 JSON（`schema_version`、`engine`、`steps`、`elapsed_us`、`exit_code`、`stdout_bytes`、`stderr_bytes`、`functions[{name,calls}]` をバイト名順、lambda は `<lambda>`、モジュール/`$async` 接頭辞除去）を書く。`--dry`/`--dump-bytecode`/`--dump-deps` とは併用不可、実行前エラーはファイルを書かず、プログラムの stdout/stderr/exit を変えない。`ST-1398` 以降：worker（`--workers > 1`）と async エントリ（`async fn main`）の呼び出しを `functions` に含める。debugger DAP/coverage lcov は未対応。

- **履歴：`v0.13.0` のケーパビリティ強制とプラグイン ABI**：strict caps（`--strict-caps` 既定、またはプログラムが何らかの cap を宣言した場合）では `cap[Env]`/`cap[Term]` が強制される。`env.get`/`has`/`get_or`/`require` は一致する `cap[Env]`（`@ "NAME"` 許可リスト、または裸/`@ "*"` で全変数）が必要、`env.vars` は許可された変数のみ返し、`std/term.*` と `io.is_tty`/`io.read_line`/`io.read_stdin` は `cap[Term]` が必要。不足時は変数名のみを表示して `VS0604` で trap する。`env.parse`、`io.eprint`/`eprintln`、`print`/stdout、`std/log` は `cap[Term]` 不要。プラグイン ABI は `VIS_PLUGIN_ABI_V3 = 3`（V1/V2 互換、manifest v3 の `timeout_ms`/`memory_max`/`fuel`。`fuel` は解析済みだが実行時未強制、`memory_max` は静的検査のみ、bytes streaming 未実装、WASI は引き続き `cap[Dir]` のみ付与）。

モジュールは`std/...`名前空間にまとめられます：引数、コレクション、文字列、数値、時間、IO、ファイルシステム、
ネットワーク、プロセス、SQLite、JSON/TOML、正規表現、暗号ヘルパーなど。失敗しうる関数は`Result[T, Error]`を返します。`ST-1417` 以降、組み込み `Error` レコードは
機械可読な `kind: str`/`code: str`（既定 `"error"`/`""`、旧 3 フィールド構文も有効）も持ち、
`Result.context` は元の `Error` の `kind`/`code` を引き継ぎます。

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
