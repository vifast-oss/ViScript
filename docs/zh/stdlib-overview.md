<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 标准库概览

[Tiếng Việt](../README.md) · [English](../en/stdlib-overview.md) · [日本語](../ja/stdlib-overview.md) · **简体中文** · [한국어](../ko/stdlib-overview.md)

`main`（`v0.90.0`，2026-12-26：**35 个模块、665 个函数**；历史 `v0.55.0` 为 665 函数/35 模块、`v0.52.0` 为 665 函数/35 模块、`v0.49.0` 为 665 函数/35 模块、`v0.48.0` 为 665 函数/35 模块、`v0.47.0` 为 665 函数/35 模块、`v0.46.0` 为 665 函数/35 模块、`v0.45.0` 为 665 函数/35 模块、`v0.44.0` 为 665 函数/35 模块、`v0.43.0` 为 665 函数/35 模块、`v0.42.0` 为 663 函数/35 模块、`v0.41.0` 为 661 函数/35 模块、`v0.40.0` 为 657 函数/35 模块、`v0.39.0` 为 654 函数/35 模块、`v0.38.0` 为 648 函数/35 模块、`v0.37.0` 为 643 函数/35 模块、`v0.36.0` 为 642 函数/35 模块、`v0.35.0` 为 641 函数/35 模块、`v0.34.0` 为 640 函数/35 模块、`v0.33.0` 为 639 函数/35 模块、`v0.32.0` 为 637 函数/35 模块、`v0.31.0` 为 635 函数/35 模块、`v0.30.0` 为 632 函数/35 模块、`v0.29.0` 为 630 函数/35 模块、`v0.28.0` 为 627 函数/35 模块、`v0.27.0` 为 624 函数/35 模块、`v0.26.0` 为 621 函数/35 模块、`v0.25.0` 为 618 函数/35 模块、`v0.24.0` 为 615 函数/35 模块、`v0.23.0` 为 612 函数/35 模块、`v0.22.0` 为 610 函数/35 模块、`v0.21.0` 为 608 函数/35 模块、`v0.20.0` 为 605 函数/35 模块、`v0.19.0` 为 603 函数/35 模块、`v0.18.0` 为 601 函数/35 模块、`v0.17.0` 为 599 函数/35 模块、`v0.16.0` 为 597 函数/35 模块、`v0.15.0` 为 594/35、`v0.14.0` 为 565/34、`v0.13.0` 为 502/34、`v0.12.0` 为 461/29）：当前面为 **35 个模块、665 个函数**（`665 = 273 Result + 70 Option + 322 非通道`）。旧版 `v0.7.0` 冻结公开 API 为 457 个函数/29 个模块，`v0.8.0` 新增 `proc.spawn_with`、`bytes.get`、`list.get_or`、`base64.encode_bytes`、`base64.decode_bytes` 并移除 `path.is_abs`（改用 `path.is_absolute`）。完整签名列表生成于仓库中的 `agent/API-STD.txt`，Web [参考页面](https://viscript.vifast.org/zh/guide/reference)提供可过滤的查阅界面。
旧版 `v0.7.0` 冻结公开 API 为 457 个函数/29 个模块，`v0.8.0` 新增 `proc.spawn_with`、`bytes.get`、`list.get_or`、`base64.encode_bytes`、`base64.decode_bytes` 并移除 `path.is_abs`（改用 `path.is_absolute`）。完整签名列表生成于仓库中的 `agent/API-STD.txt`，Web [参考页面](https://viscript.vifast.org/zh/guide/reference)提供可过滤的查阅界面。

## `main` 未发布（`ST-1703` 后 · 面向 `v0.90.0`）

扩展 `bytes` 快速路径（`bytes_contains_nhanh` 新增 `eq_ignore_ascii_case`/`strip_prefix`/`strip_suffix`/`remove_prefix`/`remove_suffix`，`coll_nhanh` 新增 `to_ascii_lowercase`/`to_ascii_uppercase`；`VD-1204`、`ADR-121`）。测试 `st1703_bytes_affix_nhanh`、`vis-interp --lib` 36/36、发布二进制 A/B interp 21 组（`taskset -c 3`）：bytesaffix 293→148 ms (−49.49%, 145 ms), strreplace −3.57% (2 ms), collops +4.55% (3 ms), strmisc +2.11% (2 ms), strsplit −1.68% (3 ms), strlookup +1.35% (3 ms), listmap +1.17% (2 ms), bytesidx +0.89% (1 ms), bytesops 0.00%, strparse −1.32% (2 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts 0.00%, strends −1.82% (1 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 −1.11% (4 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +2.99% (2 ms), opt-bench −4.17% (1 ms), mapbench 0.00%，stdout 一致。`API-STD = 665/35` 不变，无 `vis migrate`。

## 历史：`v0.89.0`（2026-12-26 发布）

双参数 `str.replace`/`replace_first`/`replace_last` 快速路径加入 `str_thay_nhanh`（`goi_ham_str.rs`，由 `eval_call` 调用；`from`/`to` 只求值一次、`replace` 不重叠、空 `from` 遵循 Rust、按 `kiem_ket_thay` 检查 `STR_MAX_BYTES` 并回落 `builtin::method`；`VD-1202`、`ADR-120`）。测试 `st1700_str_replace_nhanh`、`vis-interp --lib` 35/35、发布二进制 A/B interp 21 组（`taskset -c 3`）：strreplace 123→56 ms (−54.47%, 67 ms), collops −2.94% (2 ms), strmisc −1.04% (1 ms), strsplit +1.13% (2 ms), strlookup −0.89% (2 ms), listmap −1.14% (2 ms), bytesidx 0.00%, bytesops −1.35% (1 ms), strparse +2.01% (3 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims +2.22% (1 ms), strpreds/strascii 0.00%, strstarts −1.82% (1 ms), strends/strcontains 0.00%, listbench47 +0.93% (1 ms), showbench46 +0.82% (3 ms layout), pushbench −1.27% (1 ms), setaddbench −2.50% (1 ms), mapinsbench −4.29% (3 ms), opt-bench/mapbench 0.00%，stdout 一致。`API-STD = 665/35` 不变，无 `vis migrate`。

## 历史：`v0.88.0`（2026-12-26 发布）

无参数 `map.keys`/`map.values`、`list.reverse`（CoW）、`bytes.hex`/`bytes.list`/`bytes.reverse` 快速路径加入 helper `coll_nhanh`（`goi_ham_coll.rs`，由 `eval_call` 调用；`VD-1200`、`ADR-119`）。测试 `st1697_coll_nhanh`、`vis-interp --lib` 34/34、发布二进制 A/B interp 21 组（`taskset -c 3`）：collops 137→68 ms (−50.36%, 69 ms), strmisc +1.04% (1 ms), strsplit −1.13% (2 ms), strlookup +1.36% (3 ms), listmap −1.70% (3 ms), bytesidx +2.80% (3 ms), bytesops +1.37% (1 ms), strparse +1.38% (2 ms), strmeta +2.33% (1 ms), strupplow +1.92% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii 0.00%, strstarts −1.82% (1 ms), strends −1.79% (1 ms), strcontains −3.09% (3 ms), listbench47 −0.93% (1 ms), showbench46 −2.20% (8 ms layout), pushbench +3.95% (3 ms), setaddbench +2.56% (1 ms), mapinsbench +2.99% (2 ms), opt-bench/mapbench 0.00%，stdout 一致。`API-STD = 665/35` 不变，无 `vis migrate`。

## 历史：`v0.87.0`（2026-12-26 发布）

将 `str` 快速路径整合到 `goi_ham_str.rs`，新增 `split`（空 sep 按 VS 规则拆分 scalar）、`trim_matches`/`trim_start_matches`/`trim_end_matches`（scalar 集合）、`lines`、`split_whitespace`（`VD-1198`、`ADR-118`）。测试 `st1694_str_split_trim_matches_nhanh`、`vis-interp --lib` 33/33、发布二进制 A/B interp 21 组（`taskset -c 3`）：strmisc 204→97 ms (−52.45%, 107 ms), strsplit +2.91% (5 ms), strlookup +2.14% (5 ms), listmap +2.38% (4 ms), bytesidx +0.94% (1 ms), bytesops −1.35% (1 ms), strparse +2.10% (3 ms), strmeta −2.22% (1 ms), strupplow/strtrims/strpreds/strascii/strstarts/strends 0.00%, strcontains +1.09% (1 ms), listbench47 0.00%, showbench46 −1.11% (4 ms layout), pushbench +1.23% (1 ms), setaddbench/mapinsbench/mapbench 0.00%, opt-bench −4.17% (1 ms)，stdout 一致。`API-STD = 665/35` 不变，无 `vis migrate`。

## 历史：`v0.86.0`（2026-12-26 发布）

扩展单参数 `str` 快速路径（`remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches`）至 `str_nhanh`（主体 `goi_ham_str.rs`，由 `eval_call` 调用，参数只求值一次，不匹配 remove 返回原字符串，split once 恰为 2 部分，不重叠 matches 且空 needle 遵循 Rust；`VD-1196`、`ADR-117`）。测试 `st1691_str_split_nhanh`、`vis-interp --lib` 32/32、发布二进制 A/B interp 21 组（`taskset -c 3`）：strsplit 281→174 ms (−38.08%, 107 ms), strlookup 0.00%, listmap −1.75% (3 ms), bytesidx −0.93% (1 ms), bytesops +1.37% (1 ms), strparse −2.05% (3 ms), strmeta −2.33% (1 ms), strupplow/strtrims/strpreds 0.00%, strascii +2.17% (1 ms), strstarts 0.00%, strends +5.26% (3 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 +0.57% (2 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +1.54% (1 ms), opt-bench/mapbench 0.00%，stdout 一致。`API-STD = 665/35` 不变，无 `vis migrate`。

## 历史：`v0.85.0`（2026-12-26 发布）

扩展单参数 `str` 快速路径（`contains`/`starts_with`/`ends_with`/`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix`）至 `str_nhanh`（主体 `goi_ham_str.rs`，由 `eval_call` 调用，参数只求值一次，Unicode scalar 的 find/rfind，Rust 兼容空 needle，strip Option；`VD-1194`、`ADR-116`）。测试 `st1688_str_find_nhanh`、`vis-interp --lib` 31/31、发布二进制 A/B interp 21 组（`taskset -c 3`）：strlookup 330→216 ms (−34.55%, 114 ms), listmap −1.62% (3 ms), bytesidx −0.86% (1 ms), bytesops 0.00%, strparse 0.00%, strmeta −4.17% (2 ms), strupplow −1.96% (1 ms), strtrims −2.22% (1 ms), strpreds/strascii 0.00%, strstarts +1.85% (1 ms), strends 0.00%, strcontains +1.10% (1 ms), listbench47 −0.93% (1 ms), showbench46 −1.67% (6 ms layout), pushbench/setaddbench 0.00%, mapinsbench −1.49% (1 ms), opt-bench −3.85% (1 ms), mapbench 0.00%，stdout 一致。`API-STD = 665/35` 不变，无 `vis migrate`。

## 历史：`v0.84.0`（2026-12-26 发布）

单参数 `list.contains`/`index_of`/`last_index_of`（`goi_ham_list.rs` 的 `list_tim_nhanh`）、`map.contains_key`（扩展 `map_get_has_nhanh`）、`bytes.get(i)`（`goi_ham_bytes.rs` 的 `bytes_get_nhanh`）在 interpreter `eval_call` 中加速（参数只求值一次、结构 `eq`、负数/越界 ⇒ None；`VD-1192`、`ADR-115`）。测试 `st1685_list_map_lookup_nhanh`、`vis-interp --lib` 30/30、发布二进制 A/B interp 21 组（`taskset -c 3`）：listmap 276→173 ms (−37.32%, 103 ms), bytesidx −0.93% (1 ms), bytesops 0.00%, strparse −0.68% (1 ms), strmeta 0.00%, strupplow +2.00% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts/strends/strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 +1.63% (6 ms layout), pushbench −1.32% (1 ms), setaddbench/mapinsbench/opt-bench/mapbench 0.00%，stdout 一致。`API-STD = 665/35` 不变，无 `vis migrate`。

## 历史：`v0.83.0`（2026-12-26 发布）

单参数 `bytes` 4 个方法（`index_of`、`count`、`find_ignore_ascii_case`、`count_ignore_ascii_case`）加入 helper `bytes_contains_nhanh`（helper `bytes_contains_nhanh`，主体 `goi_ham_bytes.rs`，由 `eval_call` 调用，`VD-1190`、`ADR-114`、无 API/ABI 变更、无 `vis migrate`）：参数只求值一次，空 needle 的 `contains` 为 true，大小写变体用 `eq_ignore_ascii_case`；消除两次 R5c `format!` + `Vec` 参数 + 分派；测试 `st1682_bytes_idx_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：bytesidx 187→108 ms (−42.25%, 79 ms), bytesops +1.35% (1 ms), strparse +1.35% (1 ms), strmeta/strupplow/strtrims/strpreds/strascii/strstarts/strends/push/setadd/mapins 0.00%, strcontains +1.10% (1 ms), list +0.94% (1 ms), show +1.39% (5 ms layout), opt +4.17% (1 ms), map −5.00% (1 ms)，stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.82-bidx-0.83.md`](../vi/nang-cap-0.82-bidx-0.83.md)。

## 历史：`v0.82.0`（2026-12-26 发布）

单参数 `bytes` 谓词 6 个（`starts_with`、`ends_with`、`contains`、`starts_with_ignore_ascii_case`、`ends_with_ignore_ascii_case`、`contains_ignore_ascii_case`）快速路径（helper `bytes_contains_nhanh`，主体 `goi_ham_bytes.rs`，由 `eval_call` 调用，`VD-1188`、`ADR-113`、无 API/ABI 变更、无 `vis migrate`）：参数只求值一次，空 needle 的 `contains` 为 true，大小写变体用 `eq_ignore_ascii_case`；消除两次 R5c `format!` + `Vec` 参数 + 分派；测试 `st1679_bytes_pred_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：bytesops 194→75 ms (−61.34%, 119 ms), strparse +0.68% (1 ms), strmeta +2.27% (1 ms), strupplow +1.92% (1 ms), strtrims −2.13% (1 ms), strpreds/strascii/strstarts/strcontains/push/setadd/map 0.00%, strends +5.36% (3 ms), list −0.93% (1 ms), show +1.08% (4 ms layout), mapins +1.43% (1 ms), opt +4.00% (1 ms)，stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.81-bytes-0.82.md`](../vi/nang-cap-0.81-bytes-0.82.md)。

## 历史：`v0.81.0`（2026-12-26 发布）

无参数 `str.parse_int`/`str.parse_float`/`str.parse_bool` 快速路径（`eval_call` helper `str_parse_nhanh`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1186`、`ADR-112`、无 API/ABI 变更、无 `vis migrate`）：`Option` từ `parse::<i64>()`, `f64` hữu hạn và bool `true`/`false`；消除两次 R5c `format!` + `Vec` 参数 + 分派；测试 `st1676_str_parse_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：strparse 220→154 ms (−30.00%, 66 ms), strmeta −2.33% (1 ms), strupplow +2.00% (1 ms), strtrims/strpreds/strstarts/list/setadd/opt/map 0.00%, strascii +2.22% (1 ms), strends −1.79% (1 ms), strcontains +4.21% (4 ms bimodal; rerun 0.00%), show +1.65% (6 ms layout), push −1.30% (1 ms), mapins −2.94% (2 ms)，stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.80-parse-0.81.md`](../vi/nang-cap-0.80-parse-0.81.md)。

## 历史：`v0.80.0`（2026-12-26 发布）

无参数 `str.byte_len`/`str.char_count`/`str.reverse` 快速路径（`eval_call` helper `str_meta_nhanh`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1184`、`ADR-111`、无 API/ABI 变更、无 `vis migrate`）：`s.len()`/`s.chars().count()`/`s.chars().rev().collect()`；消除两次 R5c `format!` + `Vec` 参数 + 分派；测试 `st1673_str_meta_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：strmeta 130→43 ms (−66.92%, 87 ms), strupplow +2.00% (1 ms), strtrims +2.08% (1 ms), strpreds −2.13% (1 ms), strascii/strstarts/strends/strcontains 0.00%, list −1.80% (2 ms), show −1.57% (6 ms layout), push 0.00%, setadd −2.44% (1 ms), mapins −1.39% (1 ms), opt/map 0.00%，stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.79-meta-0.80.md`](../vi/nang-cap-0.79-meta-0.80.md)。

## 历史：`v0.79.0`（2026-12-26 发布）

无参数 `str.upper`/`str.lower` 快速路径（`eval_call` helper `str_case_nhanh`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1182`、`ADR-110`、无 API/ABI 变更、无 `vis migrate`）：Unicode `to_uppercase`/`to_lowercase`；超过 `STR_MAX_BYTES` 回退 `builtin::method` 保留 trap；消除两次 R5c `format!` + `Vec` 参数 + 分派；测试 `st1670_str_case_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：strupplow 56→50 ms (−10.71%, 6 ms), strtrims −2.13% (1 ms), strpreds/strascii/strends/list/push/setadd/map 0.00%, strstarts +1.85% (1 ms), strcontains −1.05% (1 ms), show −1.64% (6 ms layout), mapins +3.03% (2 ms), opt +4.35% (1 ms)，stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.78-upper-0.79.md`](../vi/nang-cap-0.78-upper-0.79.md)。

## 历史：`v0.78.0`（2026-12-26 发布）

无参数 `str.trim`/`trim_start`/`trim_end` 快速路径（`eval_call` helper `str_trim_nhanh`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1180`、`ADR-109`、无 API/ABI 变更、无 `vis migrate`）：按 Rust `str::trim*`（Unicode）；未裁掉任何字节时（`t.len() == s.len()`）直接返回 `recv`，不分配 `String`；消除两次 R5c `format!` + `Vec` 参数 + 分派；测试 `st1667_str_trim_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：strtrims 107→50 ms (−53.27%; rerun 99→47 ms −52.53%), strpreds +2.27% (1 ms), strascii 0.00%, strstarts/strends +1.85% (1 ms), strcontains +1.05% (1 ms), list −1.80% (2 ms), show +1.08% (4 ms layout), push/setadd/opt/map 0.00%, mapins +1.49% (1 ms)，stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.77-trim-0.78.md`](../vi/nang-cap-0.77-trim-0.78.md)。

## 历史：`v0.77.0`（2026-12-26 发布）

无参数 `str` 谓词族 7 个（`is_ascii`、`is_ascii_digit`、`is_ascii_alphabetic`、`is_ascii_alphanumeric`、`is_ascii_whitespace`、`is_alphabetic`、`is_blank`）快速路径（`eval_call` 共用 helper `str_pred_nhanh`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1178`、`ADR-108`、无 API/ABI 变更、无 `vis migrate`）：消除两次 R5c `format!` + `Vec` 参数 + 分派；保持 stdlib 契约（空串：`is_ascii`/`is_blank` true，四个 `is_ascii_*` false，`is_alphabetic` 为 Unicode）；测试 `st1664_str_pred_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：strpreds 121→43 ms (−64.46%), strascii/strstarts/strends 0.00%, strcontains bimodal first 94→99 (+5.32%, rerun 91→92 +1.10%, rerun3 91→91 0.00%), list 107→107 0.00%, show 363→367 (+1.10%, 4 ms layout, rerun +0.55%), push 76→75 (−1.32%, 1 ms), setadd 38→38 0.00%, mapins 68→67 (−1.47%, 1 ms), opt/map 0.00%，stdout 一致；strcontains 重跑 +1.10%（1 ms）/0.00%，show 重跑 +0.55%（2 ms）。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.76-pred-0.77.md`](../vi/nang-cap-0.76-pred-0.77.md)。

## 历史：`v0.76.0`（2026-12-26 发布）

无参数 `str.is_ascii()` 快速路径（`eval_call` 分支，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1176`、`ADR-107`、无 API/ABI 变更、无 `vis migrate`）：`Str` receiver、`name == "is_ascii"`、无参数、无 named 时返回 `Bool(s.is_ascii())`；消除两次 R5c `format!` + `Vec` 参数 + 分派；测试 `st1661_str_is_ascii_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：strascii 97→45 ms (−53,61%), strstarts/strends 0,00%, strcontains 92→91 (−1,09%, 1 ms), list 110→111 (+0,91%, 1 ms), show 363→368 (+1,38%, 5 ms layout), push 0,00%, setadd 38→37 (−2,63%, 1 ms), mapins/opt/map 0,00%，stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.75-isascii-0.76.md`](../vi/nang-cap-0.75-isascii-0.76.md)。

## 历史：`v0.75.0`（2026-12-26 发布）

单参数 `str.starts_with`/`str.ends_with` 快速路径（`eval_call` helper `#[inline(never)] str_contains_nhanh` 增加 `name`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1174`、`ADR-106`、无 API/ABI 变更、无 `vis migrate`）：求值参数一次并返回 `Bool`，类型不符回退 `builtin::method` 保留 trap；消除两次 R5c `format!` + `Vec` 参数；测试 `st1658_str_starts_ends_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：{AB}，stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.74-prefix-0.75.md`](../vi/nang-cap-0.74-prefix-0.75.md)。

## 历史：`v0.74.0`（2026-12-26 发布）

单参数 `str.contains(sub)` 快速路径（`eval_call` helper `#[inline(never)] str_contains_nhanh`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1172`、`ADR-105`、无 API/ABI 变更、无 `vis migrate`）：`Str` receiver、`name == "contains"`、1 个位置参数且无 named 时，求值参数一次并返回 `Bool(s.contains(sub))`；类型不符回退 `builtin::method` 保留 trap；测试 `st1655_str_contains_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：strcontains 107→92 ms（−14.02%）、strupper 59→60 ms（+1.69%，1 ms）、listbench47 0.00%、showbench46 重跑 0.00%（首次 +6.41% 布局/双峰——如实报告）、push/setadd/setrm/mapbench 0.00%、mapinsbench −10.47% 布局、opt-bench +3.70%（1 ms 噪声），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.73-contains-0.74.md`](../vi/nang-cap-0.73-contains-0.74.md)。

## 历史：`v0.73.0`（2026-12-26 发布）

通过 `StdId::from_name` 实现 `sig_of(std/*)` O(1) 查找（`crates/vis-hir/src/stdlib/api.rs`，`VD-1170`、`ADR-104`、无 API/ABI 变更、无 `vis migrate`）：将 665 个 `FUNCS.iter().find` 线性扫描替换为 `StdId::from_name(name).map(|id| &FUNCS[id.index()])`；结果相同，VM 不变；测试 `st1652_sig_of_tra_nhanh`；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：mapinsbench 132→65 ms（−50.76%）、maprmbench 162→79 ms（−51.23%）、setaddbench 42→38 ms（−9.52%，4 ms）、setrmbench 50→43 ms（−14.00%，7 ms）、listbench47 108→107 ms（−0.93%，1 ms）、showbench46 365→359 ms（−1.64%，6 ms）、pushbench 76→76 ms（0.00%）、opt-bench 23→23 ms（0.00%）、mapbench 19→19 ms（0.00%），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.72-std-lookup-0.73.md`](../vi/nang-cap-0.72-std-lookup-0.73.md)。

## 历史：`v0.72.0`（2026-12-26 发布）

单参数 `set.add(v)`/`set.remove(v)` 快速路径（`eval_call` helper `#[inline(never)] set_add_remove_nhanh`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1168`、`ADR-103`、无 API/ABI 变更、无 `vis migrate`）：`Set` receiver、1 个位置参数、无 named 且名为 `add|remove` 时，求值参数一次，`gan` 匹配目标 var 时调用 `tach_o`，随后 `Rc::make_mut(&mut rc).insert(arg)` / `.remove(&arg)`；其他回退 `builtin::method`；测试 `st1649_set_add_remove_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：setaddbench 41→37 ms（−9.76%）、setrmbench 47→39 ms（−17.02%）、pushbench 76→76 ms（0.00%）、listbench47 111→110 ms（−0.90%，1 ms）、showbench46 357→362 ms（+1.40%，5 ms 布局——如实报告）、opt-bench 23→23 ms（0.00%）、mapbench 19→19 ms（0.00%），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.71-set-add-0.72.md`](../vi/nang-cap-0.71-set-add-0.72.md)。

## 历史：`v0.71.0`（2026-12-26 发布）

单参数 `list.push(v)` 快速路径（`eval_call` helper `#[inline(never)] list_push_nhanh`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1166`、`ADR-102`、无 API/ABI 变更、无 `vis migrate`）：`List` receiver、`name == "push"`、`push_depth == 0`、恰 1 个位置参数且无 named 时，求值参数一次并以 `Rc::make_mut(rc).push(arg)` 直接更新（正确 CoW），保留独立 `var` 写回并返回 `Value::List`；其他回退 `builtin::method`；测试 `st1646_list_push_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：pushbench 94→77 ms（−18.09%）、listbench47 108→106 ms（−1.85%，2 ms）、showbench46 361→358 ms（−0.83%，3 ms）、opt-bench 24→24 ms（0.00%）、mapbench 19→19 ms（0.00%）、callbench 315→326 ms（+3.49%，11 ms 布局/双峰——如实报告，重跑 +0.33%），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.70-push-0.71.md`](../vi/nang-cap-0.70-push-0.71.md)。

## 历史：`v0.70.0`（2026-12-26 发布）

具名函数调用 `call_hfn_than` 的临时 `Vec` 池（`Interp` 末尾的 `truoc_pool: Vec<Vec<u32>>`、`old_pool: Vec<Vec<(u32, Option<Value>)>>`，`crates/vis-interp/src/interp.rs` + `goi_ham.rs`，`VD-1164`、`ADR-101`、无 API/ABI 变更、无 `vis migrate`）：复用 `old`/`truoc`，将每次调用的 SipHash `HashSet` 换为保持同一键集合的可复用线性 `Vec<u32>`；嵌套调用使用其他池缓冲；测试 `st1643_pool_goi_ham_don_bien_cuc_bo`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：callbench 402→307 ms（−23.63%）、listbench47 108→108 ms（0.00%）、showbench46 356→361 ms（+1.40%，5 ms 布局——如实报告）、opt-bench 23→23 ms（0.00%）、mapbench 19→19 ms（0.00%），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.69-pool-0.70.md`](../vi/nang-cap-0.69-pool-0.70.md)。

## 历史：`v0.69.0`（2026-12-26 发布）

单参数 `set.union/intersect/diff` 快速路径 + `set` helper 合并（`eval_call` helper `#[inline(never)] set_nhanh`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1162`、`ADR-100`、无 API/ABI 变更、无 `vis migrate`）：`Set` receiver + 1 个参数且无 named 时 `has` 返回 `Bool`，3 个集合运算走 `union_voi`/`loc_giu` 返回新 `Set`，其他回退 `builtin::method`——与 VM 一致；测试 `st1640_set_ops_nhanh`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：setopsbench 34→32 ms（−5.88%）、listbench47 116→115 ms（−0.86%，1 ms）、showbench46 355→358 ms（+0.85%，3 ms——如实报告）、opt-bench 24→23 ms（−4.17%，1 ms 噪声）、mapbench 19→19 ms（0.00%），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.68-set-0.69.md`](../vi/nang-cap-0.68-set-0.69.md)。

## 历史：`v0.68.0`（2026-12-26 发布）

单参数 `set.has(k)` 快速路径（`eval_call` helper `#[inline(never)] set_has_nhanh`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1160`、`ADR-099`、无 API/ABI 变更、无 `vis migrate`）：对 `Set` 求值键一次并返回 `Bool`，跳过 `builtin::method` 分派与参数 `Vec`；其他类型/带参数回退旧路径——与 VM 一致；测试覆盖空值；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：sethasbench 51→49 ms（−3.92%）、listbench47 110→110 ms（+0.94%，1 ms）、showbench46 365→360 ms（+0.56%，2 ms——如实报告）、opt-bench 23→23 ms（0.00%）、mapbench 19→19 ms（0.00%），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.67-len-0.68.md`](../vi/nang-cap-0.67-len-0.68.md)。

## 历史：`v0.67.0`（2026-12-26 发布）

无参 `.is_empty()` 快速路径（`eval_call` helper `#[inline(never)] is_empty_nhanh`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1158`、`ADR-098`、无 API/ABI 变更、无 `vis migrate`）：对 `str`/`list`/`map`/`set` 直接返回 `Bool`，跳过 `builtin::method` 分派与参数 `Vec`；其他类型/带参数回退旧路径——与 VM 一致；测试覆盖空值；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：isemptybench 61→45 ms（−26.23%）、listbench47 106→107 ms（+0.94%，1 ms）、showbench46 359→361 ms（+0.56%，2 ms——如实报告）、opt-bench 23→23 ms（0.00%）、mapbench 19→19 ms（0.00%），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.66-len-0.67.md`](../vi/nang-cap-0.66-len-0.67.md)。

## 历史：`v0.66.0`（2026-12-26 发布）

interpreter ASCII 字符串 `.len()` 加速（`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1156`、`ADR-097`、无 API/ABI 变更、无 `vis migrate`）：无参 `.len()` 的 `Value::Str` 分支改为 `is_ascii() ⇒ s.len()`，非 ASCII 用 `chars().count()`，与 VM `try_fast_call_method` 一致；测试覆盖 Unicode `héllo` 与 ASCII `abc`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：showbench46 365→359 ms（−1.64%）、listbench47 110→111 ms（+0.91%，1 ms）、mapbench 19→19 ms（0.00%）、opt-bench 24→23 ms（−4.17%，1 ms 超出范围如实报告），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.65-len-0.66.md`](../vi/nang-cap-0.65-len-0.66.md)。

## 历史：`v0.65.0`（2026-12-26 发布）

单参数 `map.get(k)`/`map.has(k)` 快速路径（`eval_call` helper `#[inline(never)] map_get_has_nhanh`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1154`、`ADR-096`、无 API/ABI 变更、无 `vis migrate`）：receiver `Value::Map` + `get`/`has` + 恰 1 个参数且无 named 时求值键一次并返回 `Value::opt`/`Bool`；其他走 `builtin::method`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：opt-bench 24→23 ms（−4.17%）、listbench47 107→107 ms（0.00%）、mapbench 19→19 ms（0.00%）、showbench46 365→368 ms（+0.82%，3 ms，如实报告），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.64-len-0.65.md`](../vi/nang-cap-0.64-len-0.65.md)。

## 历史：`v0.64.0`（2026-12-26 发布）

无参 `.len()` 方法调用快速路径（`eval_call`，`crates/vis-interp/src/interp/goi_ham.rs`，`VD-1152`、`ADR-095`、无 API/ABI 变更、无 `vis migrate`）：receiver 求值后，`str`（Unicode scalar 数）/`bytes`/`list`/`map`/`set` 直接返回 `Int`，跳过 `builtin::method` 分派与参数 `Vec`；其他类型/带参数走旧路径；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：showbench46 403→369 ms（−8.44%）、listbench47 108→108 ms（0.00%）、opt-bench 23→23 ms（0.00%）、mapbench 19→19 ms（0.00%），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.63-len-0.64.md`](../vi/nang-cap-0.63-len-0.64.md)。

## 历史：`v0.63.0`（2026-12-26 发布）

简单变量复合赋值 `x += rhs` 快速路径（`HStmt::Assign` 的 `AssignOp::Add` + `Var(id)`，`crates/vis-interp/src/interp/stmt.rs`，`VD-1150`、`ADR-094`、无 API/ABI 变更、无 `vis migrate`）：保持顺序 存在性 `t0566` → 求值 RHS → 整数 `checked_add`（溢出/其他类型回退 `builtin::bin`）→ charge → `kiem_ghi_duoc` → 写槽 + `ghi_ngoai`；VM 不变；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：showbench46 416→397 ms（−4.57%）、mapbench 22→19 ms（−13.64%）、opt-bench 23→23 ms（0.00%）、listbench47 107→108 ms（+0.93%，1 ms），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.62-len-0.63.md`](../vi/nang-cap-0.62-len-0.63.md)。

## 历史：`v0.62.0`（2026-12-26 发布）

十进制整数字面量快速路径（`parse_decimal_fast`，ASCII 数字 1..=18 位，`u64` 累加，回退 `parse_int_lit` 保持错误消息）以及无 `_` 浮点数字面量免临时 `String` 分配（`crates/vis-runtime/src/lit.rs`，`VD-1148`、`ADR-093`、无 API/ABI 变更、无 `vis migrate`）；interpreter/VM 共用；0 `unsafe`、无新增依赖。发布二进制 A/B（interp 21 组）：opt-bench 24→23 ms（−4.17%）、mapbench 24→22 ms（−8.33%）、listbench47 108→107 ms（−0.93%）、showbench46 429→427 ms（−0.47%），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.61-len-0.62.md`](../vi/nang-cap-0.61-len-0.62.md)。

## 历史：`v0.61.0`（2026-12-26 发布）

`HStmt::Assign` 的 `xs[i] = v`（`list[T]`/`map[K,V]`）直接写 env 槽（`VD-1146`、`ADR-092`、无 API/ABI 变更、无 `vis migrate`）：求值 index/RHS 与 charge 后，直接对 `env.get_mut(id)` 调用一次 `gan_chi_so`（不 clone `cu`、不 `tach_o`/`ghi_o`），保留 `kiem_ghi_duoc`/`ghi_ngoai` 和 CoW；VM 不变。发布二进制 A/B（interp 21 组）：listbench47 125→117 ms（−6.40%）、showbench46 446→422 ms（−5.38%）、opt-bench/mapbench 23→24 ms（+4.35%，1 ms 分辨率）。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.60-len-0.61.md`](../vi/nang-cap-0.60-len-0.61.md)。

## 历史：`v0.60.0`（2026-12-26 发布）

用 `String::with_capacity(parts.len()*8)` 为 `HExpr::Interp` 做 O(1) 容量估算（`VD-1144`、`ADR-091`、无 API/ABI 变更、无 `vis migrate`）：去掉每次求值的 `parts` 扫描，仍只分配一次；输出、顺序、`show_into`、`ExprSpec`、trap 不变；VM 不变。发布二进制 A/B（interp 11 组）：showbench46 472→428 ms（−9.32%）、listbench47 116→117 ms（+0.86% 布局噪声）、opt-bench/mapbench 0.00%。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.59-len-0.60.md`](../vi/nang-cap-0.59-len-0.60.md)。

## 历史：`v0.59.0`（2026-12-26 发布）

`HExpr::Bin` 的 `int` 比较（`Eq/Ne/Lt/Le/Gt/Ge` 直接返回 `Bool`）与非负 `%`（`checked_rem`）快速路径（`VD-1142`、`ADR-090`、无 API/ABI 变更、无 `vis migrate`）；负数/0 回退 `builtin::bin` 保留 trap；VM 不变。发布二进制 A/B（interp 11 组）：listbench47 116→116 ms（0.00%）、showbench46 461→460 ms（−0.22%）、opt-bench 25→24 ms（−4.00%）、mapbench 25→23 ms（−8.00%）。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.57-len-0.58.md`](../vi/nang-cap-0.57-len-0.58.md)。

## 历史：`v0.58.0`（2026-12-26 发布）



用 `String::with_capacity` 为 `HExpr::Interp` 字符串插值预分配缓冲区（`VD-1140`、`ADR-089`、无 API/ABI 变更、无 `vis migrate`）：按 literal.len()+1 与每个插值节点 6 字节估算；输出、求值顺序、`show_into`、trap 不变；VM 不变。发布二进制 A/B（interp 11 组）：listbench47 117→115 ms（−1.54%）、showbench46 473→462 ms（−2.33%）、opt-bench/mapbench 0.00%。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.57-len-0.58.md`](../vi/nang-cap-0.57-len-0.58.md)。

## 历史：`v0.57.0`（2026-12-26 发布）



`v0.57.0` 是**架构与性能（`worker_tick` inline guard + `worker_tick_cham`）**版本（`ST-1604`..`ST-1606`、`VD-1138`、`ADR-088`、无 API/ABI 变更、无 `vis migrate`）：`Interp::worker_tick` 在 `steps & 1023 != 0` 时返回 `None`，仅 1024 步边界调用 `worker_tick_cham`；VM 不变。发布二进制 A/B（interp 11 组）：listbench47 130→128 ms（−1.54%）、showbench46 501→477 ms（−4.79%）、opt-bench 27→26 ms（−3.70%）、mapbench 25→25 ms（0.00%）。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.56-len-0.57.md`](../vi/nang-cap-0.56-len-0.57.md)。

## 历史：`v0.56.0`（2026-12-26 发布）



`v0.56.0` 是**架构与性能（拆分 `charge`）**版本（`ST-1601`..`ST-1603`、`VD-1136`、`ADR-087`、无 API/ABI 变更、无 `vis migrate`）：将 `charge` 拆为 inline fast-path + `charge_cham`（`VD-1136`、`ADR-087`、无 API/ABI 变更、无 `vis migrate`）；VM 不变。发布二进制 A/B（interp 11 组）：listbench47 126→120 ms（−4.76%）、showbench46 546→511 ms（−6.41%）、opt-bench 31→29 ms（−6.45%）、mapbench 27→25 ms（−7.41%）。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.55-len-0.56.md`](../vi/nang-cap-0.55-len-0.56.md)。

## 历史：`v0.55.0`（2026-12-26 发布）

`v0.55.0` 是**架构与性能（预算关闭时跳过 `charge`）**版本（`ST-1598`..`ST-1600`、`VD-1134`、`ADR-086`、无 API/ABI 变更、无 `vis migrate`）：`Interp` 构造时捕获 `budget_on`，关闭时 `charge` 立即返回 `None`；VM 不变。发布二进制 A/B（interp 11 组）：`listbench47` 129→126 ms（−2.33%）、`showbench46` 532→518 ms（−2.63%）、`opt-bench`/`mapbench` 0.00%。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.54-len-0.55.md`](../vi/nang-cap-0.54-len-0.55.md)。

## 历史：`v0.54.0`（2026-12-26 发布）

`v0.54.0` 是**架构与性能（`x = x + rhs` fast-path）**版本（`ST-1595`..`ST-1597`、`VD-1132`、`ADR-085`、无 API/ABI 变更、无 `vis migrate`）：`HStmt::Assign` 的 `x = x + rhs` fast-path，VM 不变。发布二进制 A/B（interp 11 组）：`listbench47` 134→128 ms（−4.48%）、`opt-bench` 29→28 ms（−3.45%）、`showbench46`/`mapbench` 0.00%。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.53-len-0.54.md`](../vi/nang-cap-0.53-len-0.54.md)。

## 历史：`v0.53.0`（2026-12-26 发布）

`v0.53.0` 是**架构与性能（单变量赋值 fast-path + `#[inline]` value-ops）**版本（`ST-1592`..`ST-1594`、`VD-1130`、`ADR-084`、无 API/ABI 变更、无 `vis migrate`）：`HStmt::Assign` 的 `Var(id)` `Set` fast-path、`#[inline]` `gan_chi_so`/`doc_chi_so`/`dat`/`chi_so`；VM 不变。发布二进制 A/B（interp 9 组）：`listbench47` 141→133 ms（−5.67%）、`opt-bench` 31→30 ms（−3.23%）、`showbench46` −3.31%（波动大，不宣称）、`mapbench` 0.00%。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.52-len-0.53.md`](../vi/nang-cap-0.52-len-0.53.md)。

## 历史：`v0.52.0`（2026-12-26 发布）

`v0.52.0` 是**架构与性能（`int op int` fast-path）**版本（`ST-1589`..`ST-1591`、`VD-1128`、`ADR-083`、无 API/ABI 变更、无 `vis migrate`）：`eval.rs` 的 `HExpr::Bin` 的 `_` 分支对 `(Int, Int)` 的 `Add`/`Sub`/`Mul` 通过 `checked_*` 直接返回 `Value::Int`，溢出/其他回退 `builtin::bin`；VM 不变。发布二进制 A/B（interp 5 组）：`listbench47` 150→139 ms（−7.33%）、`opt-bench` 31→30 ms（−3.23%）、`showbench46` −0.92%（不宣称）、`mapbench` 0.00%。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.51-len-0.52.md`](../vi/nang-cap-0.51-len-0.52.md)。

## 历史：`v0.51.0`（2026-12-26 发布）

`v0.51.0` 是**架构与性能（`assign_depth` fast-path）**版本（`ST-1586`..`ST-1588`、`VD-1126`、`ADR-082`、无 API/ABI 变更、无 `vis migrate`）：`xs[i] = v` 的基为 `Var(id)` 且 `sym_ty[id]` 为 `List(el)`/`Map(_, v)` 时直接取 `dep = opt_depth_ty`，否则保留 `assign_depth`；VM 不变。发布二进制 A/B（interp 5 组）：`listbench47` 167→152 ms（−8.98%）、`showbench46` −0.19%（噪声）、`opt-bench`/`mapbench` 0.00%。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.50-len-0.51.md`](../vi/nang-cap-0.50-len-0.51.md)。

## 历史：`v0.50.0`（2026-12-26 发布）

`v0.50.0` 是**架构与性能（interpreter 内部符号表 FNV 哈希）**版本（`ST-1583`..`ST-1585`、`VD-1124`、`ADR-081`、无 API/ABI 变更、无 `vis migrate`）：`FnvMap`/`FnvSet`（`vis_core::value::Fnv`）；`fns`/`lam_params`/`consts`/`const_dang`/`tags`/`sym_ty`/`fn_rets`/`mutable`/`enum_tags`/`rec_ghi` 与 frame `mutable` 改为 FNV；VM 不变。发布二进制 A/B（interp 5 组）：`listbench47` 180→168 ms（−6.67%）、`opt-bench` 32→31 ms（−3.12%）、`mapbench` 28→27 ms（−3.57%）、`showbench46` 噪声内。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.49-len-0.50.md`](../vi/nang-cap-0.49-len-0.50.md)。

## 历史：`v0.49.0`（2026-12-26 发布）

`v0.49.0` 是**架构与性能（interpreter 热路径）**版本（`ST-1580`..`ST-1582`、`VD-1122`、`ADR-080`、无 API/ABI 变更、无 `vis migrate`）：`vao_expr` 仅在 `steps & 1023 == 0` 时调用 `worker_tick`；`HExpr::Index` 对界内 `List`/`Bytes`/`Map` 走快速路径，其余回退 `index_of` 保持 trap 逐字节一致。发布二进制 A/B（interp 5 组）：`listbench47` 193→183 ms（−5.18%）、`showbench46` 584→545 ms（−6.68%）、`opt-bench` 35→32 ms（−8.57%）。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.48-len-0.49.md`](../vi/nang-cap-0.48-len-0.49.md)。

## 历史：`v0.48.0`（2026-12-26 发布）

`v0.48.0` 是**架构与性能（禁用预算 fast-path）**版本（`ST-1577`..`ST-1579`、`VD-1120`、`ADR-079`、无 API/ABI 变更、无 `vis migrate`）：`thread_local! BUDGET_ON: Cell<bool>` 与 `Budget.enabled` 同步；预算关闭时 `fee::charge` 无需 `borrow_mut` 返回 `None`；`fee::charge`/`Interp::charge` 加 `#[inline]`；启用预算/quota/trace 不变。发布二进制 A/B（interp 5 组、`--unlimited-budget`）：`listbench47` 220→189 ms（−14.09%）、`showbench46` 671→582 ms（−13.26%）、`opt-bench` 39→34 ms（−12.82%），默认预算在噪声内无回退。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.47-len-0.48.md`](../vi/nang-cap-0.47-len-0.48.md)。

## 历史：`v0.47.0`（2026-12-26 发布）

`v0.47.0` 是**架构与性能（interpreter `EnvMap` FNV 哈希）**版本（`ST-1574`..`ST-1576`、`VD-1118`、`ADR-078`、无 API/ABI 变更、无 `vis migrate`）：`EnvMap = HashMap<u32, Value, BuildHasherDefault<Fnv>>`、`Env = Rc<RefCell<EnvMap>>`、更新构造/GC/测试、VM 不变。发布二进制 A/B（interp 5 组）：`listbench47` 251→220 ms（−12.35%）、`listbench_orig` 24→21 ms（−12.50%）、`showbench46` 730→667 ms（−8.63%）、`jsonfloatbench46` 231→225 ms（−2.60%）、`opt-bench` 42→40 ms（−4.76%）。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.46-len-0.47.md`](../vi/nang-cap-0.46-len-0.47.md)。

## 历史：`v0.46.0`（2026-12-26 发布）

`v0.46.0` 是**架构与性能（`Show`/JSON 格式化）**版本（`ST-1571`..`ST-1573`、`VD-1116`、`ADR-077`、无 API/ABI 变更、无 `vis migrate`）：`Value::show_into` 对 char/float/size/duration/percent/bytes 直接调用 `show_*_into`；`json::float_json_into`/`Enc::so_float` 直接写入缓冲区；VM `fast_interp` 使用 `show_char_into`/`show_into`；Show/JSON byte-identical。发布二进制 A/B（5 组）：`showbench` 500,000 轮 VM 527→420 ms（−20.30%）、interp 811→726 ms（−10.48%）；`jsonfloatbench` 200,000 轮 VM 173→147 ms（−15.03%）、interp 270→232 ms（−14.07%）。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.45-len-0.46.md`](../vi/nang-cap-0.45-len-0.46.md)。

## 历史：`v0.45.0`（2026-12-26 发布）

`v0.45.0` 是**架构与性能（字符串插值）**版本（`ST-1568`..`ST-1570`、`VD-1114`、`ADR-076`、无 API/ABI 变更、无 `vis migrate`）：公开 `Value::show_into`；interpreter frame/sync 插值改为直接向缓冲区 `push_str`/`show_into`（移除 `format!("{out}{piece}")`/临时 `v.show()`）；Show byte-identical，VM `fast_interp` 不变。发布二进制 A/B（2,000,000 轮 `"k{i}"`、`taskset -c 2`、`--interp --time --no-cache --unlimited-budget`、5 组）：median interp 567 → 530 ms（−6.53%），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.44-len-0.45.md`](../vi/nang-cap-0.44-len-0.45.md)。

## 历史：`v0.44.0`（2026-12-26 发布）

`v0.44.0` 是**架构与性能**版本（`ST-1565`..`ST-1567`、`VD-1112`、`ADR-075`、无 API/ABI 变更、无 `vis migrate`）：重构 `stream` pull 热路径（`stream_pull.rs`）——`pull_ops(host, src, ops, span)` 使用 `split_last_mut`，移除 `enum Buoc` 及每个元素上的 callback/`Rc` clone（`Map`/`Filter`/`FilterMap`/`TakeWhile`/`DropWhile`/`FlatMap`），保持惰性语义/`ST-1409`/trap/reentry。发布二进制 A/B（`streambench` 2000 轮、`taskset -c 2`、5 组交替）：VM 847 → 819 ms（−3.31%）、interp 1894 → 1840 ms（−2.85%），stdout 一致。`API-STD = 665/35` 不变。详见 [`../vi/nang-cap-0.43-len-0.44.md`](../vi/nang-cap-0.43-len-0.44.md)。

## 历史：`v0.43.0`（2026-12-26 发布）

`v0.43.0` 是**增量**版本（`ST-1562`..`ST-1564`、`VD-1110`、`ADR-074`，无 `vis migrate`）：新增 `bytes` 2 个分块操作（`chunks_exact(data, size) -> list[bytes]`：`size <= 0` 触发带函数名的 trap `VS0501`、空 ⇒ `[]`、`size > len` ⇒ `[]`、返回 `floor(len/size)` 个长度恰为 `size` 的连续块并丢弃末尾余数、与 Rust `slice::chunks_exact` 一致；`rchunks(data, size) -> list[bytes]`：`size <= 0` 触发 `VS0501` trap、空 ⇒ `[]`、`size >= len` ⇒ `[data]`、从右向左切分且最左块可更短、与 Rust `slice::rchunks` 一致）；`MAX_LIST_ELEMS` trap、字节单位、二进制安全、无新增上限 ⇒ `API-STD = 665/35`。详见 [`../vi/nang-cap-0.42-len-0.43.md`](../vi/nang-cap-0.42-len-0.43.md)。

## 历史：`v0.42.0`（2026-12-26 发布）

`v0.42.0` 是**增量**版本（`ST-1559`..`ST-1561`、`VD-1108`、`ADR-073`，无 `vis migrate`）：新增 `bytes` 定长分块/滑动窗口 2 个操作（`chunks(data, size) -> list[bytes]`：`size <= 0` 触发带函数名的 trap `VS0501`、空 ⇒ `[]`、`size >= len` ⇒ `[data]`、与 Rust `slice::chunks` 一样最后一块可更短；`windows(data, size) -> list[bytes]`：`size <= 0` 触发 `VS0501` trap、`size > len` ⇒ `[]`、从左到右重叠窗口、与 Rust `slice::windows` 一致）；`MAX_LIST_ELEMS` trap、字节单位、二进制安全、无新增上限 ⇒ `API-STD = 663/35`。详见 [`../vi/nang-cap-0.41-len-0.42.md`](../vi/nang-cap-0.41-len-0.42.md)。

## 历史：`v0.41.0`（2026-12-26 发布）

`v0.41.0` 是**增量**版本（`ST-1556`..`ST-1558`、`VD-1106`、`ADR-072`，无 `vis migrate`）：新增 `bytes` 前后缀 4 个操作（`remove_prefix`/`remove_suffix` 不报错，`strip_prefix`/`strip_suffix` 返回 `bytes?`）；字节单位、二进制安全、无新增上限 ⇒ `API-STD = 661/35`。详见 [`../vi/nang-cap-0.40-len-0.41.md`](../vi/nang-cap-0.40-len-0.41.md)。

## 历史：`v0.40.0`（2026-12-26 发布）

`v0.40.0` 是**增量**版本（`ST-1553`..`ST-1555`、`VD-1104`、`ADR-071`，无 `vis migrate`）：新增 `bytes.is_empty`（空 ⇒ true）、`bytes.repeat(data, n)`（`n < 0` 触发 trap `VS0501`，空数据 ⇒ 任意 `n >= 0` 为 `b""`，合计 > `MAX_BYTES` 10^7 触发 trap，与 `str.repeat` 约定一致）、`bytes.reverse`（字节序反转、二进制安全）；非通道、无新增上限 ⇒ `API-STD = 657/35`。详见 [`../vi/nang-cap-0.39-len-0.40.md`](../vi/nang-cap-0.39-len-0.40.md)。

## 历史：`v0.39.0`（2026-12-25 发布）

`v0.39.0` 是**增量**版本（`ST-1550`..`ST-1552`、`VD-1102`、`ADR-070`，无 `vis migrate`）：`bytes` 新增 6 个 ASCII 分类谓词（`is_ascii_hexdigit`/`is_ascii_lowercase`/`is_ascii_uppercase`/`is_ascii_control`/`is_ascii_graphic`/`is_ascii_punctuation`，非空且所有字节属于对应组，Rust `u8::is_ascii_*`）；二进制安全、非通道、无新增上限 ⇒ `API-STD = 654/35`。详见 [`../vi/nang-cap-0.38-len-0.39.md`](../vi/nang-cap-0.38-len-0.39.md)。

## 历史：`v0.38.0`（2026-12-25 发布）

`v0.38.0` 是**增量**版本（`ST-1547`..`ST-1549`、`VD-1100`、`ADR-069`，无 `vis migrate`）：`bytes.is_ascii`（所有字节 < 0x80，空 ⇒ true）、`bytes.is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace`（非空且所有字节属于对应组；遵循 Rust `u8::is_ascii_*` 表，whitespace 不含 VT 0x0B，与 `str.is_ascii*` 约定一致）；二进制安全、非通道、无新增上限 ⇒ `API-STD = 648/35`（`648 = 273 Result + 68 Option + 307 非通道`）。详见 [`../vi/nang-cap-0.37-len-0.38.md`](../vi/nang-cap-0.37-len-0.38.md)。

## 历史：`v0.37.0`（2026-12-25 发布）

`v0.37.0` 是**增量**版本（`ST-1544`..`ST-1546`、`VD-1098`、`ADR-068`，无 `vis migrate`）：`bytes.split_terminator(data, sep) -> list[bytes]` 按不重叠匹配从左到右拆分，当 `data` 以 `sep` 结尾时去掉末尾空部分（遵循 Rust `str::split_terminator` 字节表；超过 `MAX_LIST_ELEMS` 触发 trap）；二进制安全、非通道、无新增上限 ⇒ `API-STD = 643/35`（`643 = 273 Result + 68 Option + 302 非通道`）。详见 [`../vi/nang-cap-0.36-len-0.37.md`](../vi/nang-cap-0.36-len-0.37.md)。

## 历史：`v0.36.0`（2026-12-25 发布）

`v0.36.0` 是**增量**版本（`ST-1541`..`ST-1543`、`VD-1096`、`ADR-067`，无 `vis migrate`）：`bytes.split_inclusive(data, sep) -> list[bytes]` 按不重叠匹配从左到右拆分，并在每部分末尾保留 `sep`（最后的剩余部分除外），遵循 Rust `str::split_inclusive` 字节表（空 `sep`：`b"abc"` ⇒ `[b"", b"a", b"b", b"c"]`，`b""` ⇒ `[b""]`；`b"a,b,"`/`b","` ⇒ `[b"a,", b"b,"]`；空 `data` + 非空 `sep` ⇒ `[]`；超过 `MAX_LIST_ELEMS` 触发 trap）；含 `0x00`/`0x80..=0xFF` 的二进制安全、非通道、无新增上限 ⇒ `API-STD = 642/35`（`642 = 273 Result + 68 Option + 301 非通道`）。详见 [`../vi/nang-cap-0.35-len-0.36.md`](../vi/nang-cap-0.35-len-0.36.md)。

## 历史：`v0.35.0`（2026-12-25 发布）

`v0.35.0` 是**增量**版本（`ST-1538`..`ST-1540`、`VD-1094`、`ADR-066`，无 `vis migrate`）：`bytes.rsplitn(data, sep, n) -> list[bytes]` 从右向左拆成最多 `n` 部分，按右→左顺序返回（Rust `str::rsplitn` 字节表；空 `sep` 遵循 Rust 表，最多 `len(data)+2` 部分；`n < 0` ⇒ 含函数名的 `VS0501` trap，`n=0` ⇒ `[]`，`n=1` ⇒ `[data]`；超过 `MAX_LIST_ELEMS` 触发 trap）；含 `0x00`/`0x80..=0xFF` 的二进制安全、非通道、无新增上限 ⇒ `API-STD = 641/35`（`641 = 273 Result + 68 Option + 300 非通道`）。详见 [`../vi/nang-cap-0.34-len-0.35.md`](../vi/nang-cap-0.34-len-0.35.md)。

## 历史：`v0.34.0`（2026-12-25 发布）

`v0.34.0` 是**增量**版本（`ST-1535`..`ST-1537`、`VD-1092`、`ADR-065`，无 `vis migrate`）：`bytes.count_ignore_ascii_case(data, needle) -> int` 按 `eq_ignore_ascii_case` 统计从左到右不重叠的出现次数（折叠 ASCII `A-Z`/`a-z`；其余字节含 `0x00`/`0x80..=0xFF` 必须完全相同；空 `needle` ⇒ `data.len() + 1`，`b""` ⇒ `1`；不匹配/更长 ⇒ `0`）；无分配、非通道、无新增上限、二进制安全 ⇒ `API-STD = 640/35`（`640 = 273 Result + 68 Option + 299 非通道`）。详见 [`../vi/nang-cap-0.33-len-0.34.md`](../vi/nang-cap-0.33-len-0.34.md)。

## 历史：`v0.33.0`（2026-12-25 发布）

`v0.33.0` 是**增量**版本（`ST-1532`..`ST-1534`、`VD-1090`、`ADR-064`，无 `vis migrate`）：`bytes.find_ignore_ascii_case(data, needle) -> int?` 返回首个 ASCII 忽略大小写匹配的字节偏移（空 needle ⇒ `Some(0)`，更长/不匹配 ⇒ `None`），`bytes.contains_ignore_ascii_case(data, needle) -> bool` 检查是否存在匹配（空 needle ⇒ `true`）；无分配、二进制安全含 `0x00`/`0x80..=0xFF`、无新增上限 ⇒ `API-STD = 639/35`（`639 = 273 Result + 68 Option + 298 非通道`）。详见 [`../vi/nang-cap-0.32-len-0.33.md`](../vi/nang-cap-0.32-len-0.33.md)。

## 历史：`v0.32.0`（2026-12-25 发布）

`v0.32.0` 是**增量**版本（`ST-1529`..`ST-1531`、`VD-1088`、`ADR-063`，无 `vis migrate`）：`bytes.starts_with_ignore_ascii_case(data, prefix) -> bool` 与 `bytes.ends_with_ignore_ascii_case(data, suffix) -> bool` 按 ASCII 忽略大小写检查开头/结尾（折叠 `A-Z`/`a-z`；其余字节含 `0x00`/`0x80..=0xFF` 必须完全相同；空 prefix/suffix ⇒ `true`）；线性、无分配、无错误通道、无新增上限 ⇒ `API-STD = 637/35`（`637 = 273 Result + 67 Option + 297 非通道`）。详见 [`../vi/nang-cap-0.31-len-0.32.md`](../vi/nang-cap-0.31-len-0.32.md)。

## 历史：`v0.31.0`（2026-12-25 发布）

`v0.31.0` 是**增量**版本（`ST-1526`..`ST-1528`、`VD-1086`、`ADR-062`，无 `vis migrate`）：`bytes.eq_ignore_ascii_case(a, b) -> bool` 按 ASCII 忽略大小写比较（同长度，折叠 A-Z/a-z，其余字节含 `0x00`/`0x80..=0xFF` 必须完全相同）、`bytes.to_ascii_lowercase(data) -> bytes`（`A-Z`→`a-z`）、`bytes.to_ascii_uppercase(data) -> bytes`（`a-z`→`A-Z`）；仅改变 ASCII 字母，线性、无错误通道、无新增上限 ⇒ `API-STD = 635/35`（`635 = 273 Result + 67 Option + 295 非通道`）。详见 [`../vi/nang-cap-0.30-len-0.31.md`](../vi/nang-cap-0.30-len-0.31.md)。

## 历史：`v0.30.0`（2026-12-25 发布）

`v0.30.0` 是**增量**版本（`ST-1523`..`ST-1525`、`VD-1084`、`ADR-061`，无 `vis migrate`）：`bytes.splitn(data, sep, n) -> list[bytes]` 最多拆成 `n` 部分（最后部分保留含未使用分隔符的剩余内容；`sep` 为空遵循 Rust `str::splitn` 字节表；`n=0` ⇒ `[]`，`n=1` ⇒ `[data]`），`bytes.replace_n(data, old, new, n) -> bytes` 从左到右替换最多 `n` 个不重叠匹配（`old` 为空遵循 Rust `replacen` 字节表；`n=0` ⇒ 副本）；`n < 0` ⇒ 带函数名的 `VS0501` trap；二进制安全，上限 `MAX_LIST_ELEMS`/`MAX_BYTES` ⇒ `API-STD = 632/35`（`632 = 273 Result + 67 Option + 292 非通道`）。详见 [`../vi/nang-cap-0.29-len-0.30.md`](../vi/nang-cap-0.29-len-0.30.md)。

## 历史：`v0.29.0`（2026-12-25 发布）

`v0.29.0` 是**增量**版本（`ST-1520`..`ST-1522`、`VD-1082`、`ADR-060`，无 `vis migrate`）：`bytes.trim_ascii`/`bytes.trim_ascii_start`/`bytes.trim_ascii_end` 按 Rust `u8::is_ascii_whitespace` 的 ASCII 空白集合（space/TAB/LF/FF/CR；不含 VT 0x0B、NUL、0x85、0xA0、≥0x80）从两端/开头/结尾删除；线性、二进制安全、无错误通道、无新增资源上限 ⇒ `API-STD = 630/35`（`630 = 273 Result + 67 Option + 290 非通道`）。详见 [`../vi/nang-cap-0.28-len-0.29.md`](../vi/nang-cap-0.28-len-0.29.md)。

## 历史：`v0.28.0`（2026-12-25 发布）

`v0.28.0` 是**增量**版本（`ST-1517`..`ST-1519`、`VD-1080`、`ADR-059`，无 `vis migrate`）：`bytes.trim_start_matches`/`bytes.trim_end_matches(bytes, bytes) -> bytes` 在开头/结尾删除重复的 `pattern`（空 pattern ⇒ 原 `data`；不匹配或更长 ⇒ 原 `data`；全部匹配 ⇒ `b""`），`bytes.trim_matches(bytes, bytes) -> bytes` 先删开头再删剩余部分结尾（不交叉：`b"aaa"`/`b"aa"` ⇒ `b"a"`、`b"ababa"`/`b"aba"` ⇒ `b"ba"`）；均线性、二进制安全含 `0x00`/`0xFF`、无新增资源上限 ⇒ `API-STD = 627/35`（`627 = 273 Result + 67 Option + 287 非通道`）。详见 [`../vi/nang-cap-0.27-len-0.28.md`](../vi/nang-cap-0.27-len-0.28.md)。

## 历史：`v0.27.0`（2026-12-25 发布）

`v0.27.0` 是**增量**版本（`ST-1514`..`ST-1516`、`VD-1078`、`ADR-058`，无 `vis migrate`）：`bytes.last_index_of(bytes, bytes) -> int?` 返回 `needle` 的最后一个字节偏移（空 needle ⇒ `Some(data.len())`；允许重叠 `b"aaaa"`/`b"aa"` ⇒ `Some(2)`；不匹配或 needle 更长 ⇒ `None`），`bytes.contains(bytes, bytes) -> bool` 判断子字节串包含（空 needle ⇒ `true`），`bytes.count(bytes, bytes) -> int` 统计从左到右非重叠出现次数（空 needle ⇒ `data.len() + 1`，`b""`/`b""` ⇒ `1`）；三者均零分配、线性、二进制安全含 `0x00`/`0xFF` ⇒ `API-STD = 624/35`（`624 = 273 Result + 67 Option + 284 非通道`）。详见 [`../vi/nang-cap-0.26-len-0.27.md`](../vi/nang-cap-0.26-len-0.27.md)。

## 历史：`v0.26.0`（2026-12-25 发布）

`v0.26.0` 是**增量**版本（`ST-1511`..`ST-1513`、`VD-1076`、`ADR-057`，无 `vis migrate`）：`bytes.trim(bytes, bytes) -> bytes` 从 `data` 两端删除所有出现在 `cutset` 字节集合中的字节（空 cutset ⇒ 原 `data`；所有字节都在集合中 ⇒ `b""`；二进制安全含 `0x00`/`0xFF`）；`bytes.trim_start`/`bytes.trim_end` 仅删除开头/结尾；三者均无错误通道、用 256 项表线性时间、无新增资源上限 ⇒ `API-STD = 621/35`（`621 = 273 Result + 66 Option + 282 非通道`）。详见 [`../vi/nang-cap-0.25-len-0.26.md`](../vi/nang-cap-0.25-len-0.26.md)。

## 历史：`v0.25.0`（2026-12-25 发布）

`v0.25.0` 是**增量**版本（`ST-1508`..`ST-1510`、`VD-1074`、`ADR-056`，无 `vis migrate`）：`bytes.rsplit(bytes, bytes) -> list[bytes]` 从右到左拆分并按反序返回（含空分隔符遵循 Rust `rsplit` 约定；超过 `MAX_LIST_ELEMS` ⇒ 资源陷阱）；`bytes.replace_first`/`bytes.replace_last(bytes, bytes, bytes) -> bytes` 替换首个/最后一个不重叠匹配（空 old 在开头插入/末尾追加；超过 `MAX_BYTES` ⇒ 资源陷阱）⇒ `API-STD = 618/35`（`618 = 273 Result + 66 Option + 279 非通道`）。详见 [`../vi/nang-cap-0.24-len-0.25.md`](../vi/nang-cap-0.24-len-0.25.md)。

## 历史：`v0.24.0`（2026-12-25 发布）

## 历史：`v0.24.0`（2026-12-25 发布）

`v0.24.0` 是**增量**版本（`ST-1505`..`ST-1507`、`VD-1072`、`ADR-055`，无 `vis migrate`）：`bytes.join(list[bytes], bytes) -> bytes` 用分隔符连接（空列表 ⇒ `b""`，单元素 ⇒ 副本，超过 `MAX_BYTES` ⇒ 与 `concat` 相同的资源陷阱）；`bytes.split_once(bytes, bytes) -> list[bytes]?` 与 `bytes.rsplit_once(bytes, bytes) -> list[bytes]?` 在首个/最后一个不重叠匹配处拆为 `Some([prefix, suffix])` 或 `None`（空分隔符遵循 Rust `split_once`/`rsplit_once`）⇒ `API-STD = 615/35`（`615 = 273 Result + 66 Option + 276 非通道`）。详见 [`../vi/nang-cap-0.23-len-0.24.md`](../vi/nang-cap-0.23-len-0.24.md)。

## 历史：`v0.23.0`（2026-12-25 发布）

## 历史：`v0.23.0`（2026-12-25 发布）

`v0.23.0` 是**增量**版本（`ST-1502`..`ST-1504`、`VD-1070`、`ADR-054`，无 `vis migrate`）：`bytes.split(bytes, bytes) -> list[bytes]` 与 `bytes.replace(bytes, bytes, bytes) -> bytes` 为 `bytes` 直接新增二进制拆分/替换（从左到右不重叠、保留空片段；空分隔符按单字节拆分；空 old 在每个字节边界插入 new；超出 `MAX_LIST_ELEMS`/`MAX_BYTES` 时与 `concat` 一样触发陷阱）⇒ `API-STD = 612/35`（`612 = 273 Result + 64 Option + 275 非通道`）。详见 [`../vi/nang-cap-0.22-len-0.23.md`](../vi/nang-cap-0.22-len-0.23.md)。

## 历史：`v0.22.0`（2026-12-25 发布）

`v0.22.0` 是**增量**版本（`ST-1499`..`ST-1501`、`VD-1068`、`ADR-053`，无 `vis migrate`）：`base64.encode_url_str(str) -> str` 与 `base64.decode_url_str(str) -> Result[str, Error]` 为 `str` 直接新增 URL-safe RFC 4648 §5（无 padding，UTF-8 bytes）；解码遵循 `decode_url` 规则/错误并严格校验 UTF-8（非法 UTF-8 返回数据 `Err(Error)`）⇒ `API-STD = 610/35`（`610 = 273 Result + 64 Option + 273 非通道`）。详见 [`../vi/nang-cap-0.21-len-0.22.md`](../vi/nang-cap-0.21-len-0.22.md)。

## 历史：`v0.21.0`（2026-12-25 发布）

`v0.21.0` 是**增量**版本（`ST-1496`..`ST-1498`、`VD-1066`、`ADR-052`，无 `vis migrate`）：`compress.gzip_encode_level(bytes, int) -> Result[bytes, Error]`、`compress.zlib_encode_level(bytes, int) -> Result[bytes, Error]` 与 `compress.deflate_encode_level(bytes, int) -> Result[bytes, Error]` 支持 0..=9 压缩级别（0 不压缩、9 最大、6 与现有 `*_encode` 默认一致）；越界不 panic，返回数据 `Err(Error)` `"mức nén phải trong 0..=9"` ⇒ `API-STD = 608/35`（`608 = 272 Result + 64 Option + 272 非通道`）。详见 [`../vi/nang-cap-0.20-len-0.21.md`](../vi/nang-cap-0.20-len-0.21.md)。

## 历史：`v0.20.0`（2026-12-25 发布）

`v0.20.0` 是**增量**版本（`ST-1493`..`ST-1495`、`VD-1064`、`ADR-051`，无 `vis migrate`）：`compress.deflate_encode(bytes) -> Result[bytes, Error]` 与 `compress.deflate_decode(bytes) -> Result[bytes, Error]` 新增原始 DEFLATE（RFC 1951，无 zlib/gzip 头、无校验和），使用 `flate2` 的 `DeflateEncoder`/`DeflateDecoder`（`Compression::default`），解压输出上限 **64 MiB**（`COMPRESS_MAX_OUTPUT_BYTES`）；数据损坏或超限返回 `Err(Error)`、不 panic，gzip/zlib/deflate 格式不自动识别 ⇒ `API-STD = 605/35`（`605 = 269 Result + 64 Option + 272 非通道`）。详见 [`../vi/nang-cap-0.19-len-0.20.md`](../vi/nang-cap-0.19-len-0.20.md)。

## 历史：`v0.19.0`（2026-12-25 发布）

`v0.19.0` 是**增量**版本（`ST-1489`..`ST-1492`、`VD-1062`、`ADR-050`，无 `vis migrate`）：新增 `base64.encode_url_bytes(bytes) -> str` 与 `base64.decode_url_bytes(str) -> Result[bytes, Error]`（RFC 4648 §5 URL-safe、无 padding，错误与 `decode_url` 一致）⇒ `API-STD = 603/35`（`603 = 267 Result + 64 Option + 272 非通道`）；编码优化使用 `Vec<u8>`/`from_utf8` 与 256 字节查表（base64 encode A/B 约 −35%/−39%，hex encode+decode 约 −20%/−9%），输出与错误位置不变。详见 [`../vi/nang-cap-0.18-len-0.19.md`](../vi/nang-cap-0.18-len-0.19.md)。

## 历史：`v0.18.0`（2026-12-25 发布）

`v0.18.0` 是**增量**版本（`ST-1485`..`ST-1488`、`VD-1060`、`ADR-049`，无 `vis migrate`）：`http.get_resp_bytes`/`http.get_resp_bytes_timeout` 为二进制 GET，对所有 HTTP 状态返回 `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}`（不跟随重定向、2xx gzip、cookie jar、H1/H2 sync + async reactor、cap fail-closed）⇒ `API-STD = 601/35`（`601 = 266 Result + 64 Option + 271 非通道`）。`base64` 解码改用 256 字节查表（padding/尾位规则与错误消息不变；16 KB × 1000 A/B：interp 89→21 ms，VM 85→20 ms，约 −76%）。详见 [`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md)。

## 历史：`v0.17.0`（2026-12-25 发布）

`v0.17.0` 是**增量**版本（`ST-1482`..`ST-1484`、`VD-1058`，无 `vis migrate`）：`http.request_bytes`/`http.request_bytes_timeout` 接收二进制 `bytes` 请求体（8 MiB 上限），对所有 HTTP 状态返回 `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}`（不跟随重定向，H1/H2 sync + async reactor `DayDuBytes`，cap fail-closed）；`API-STD = 599/35`（`599 = 264 Result + 64 Option + 271 非通道`）。非目标：`request_bytes` 重定向/流式请求体、二进制 multipart、`get_bytes*` 仅 GET、TLS/HTTP2 服务器、`Future`/`Iterator`/`Decimal`/`@json`/`@cfg`、labeled break、std named/default 参数、coherence/orphan、插件 bytes streaming、DAP/coverage、ViShell job control；未运行 soak 24h。详见 [`../vi/nang-cap-0.16-len-0.17.md`](../vi/nang-cap-0.16-len-0.17.md)。

## 历史：`v0.16.0`（2026-12-25 发布）

历史 `v0.16.0` 是**增量**版本（`ST-1449`..`ST-1479`、`VD-1056`，无 `vis migrate`）：`http.get_bytes`/`http.get_bytes_timeout` 二进制 GET（原始字节、重定向最多 5 次、cookie jar、gzip、8 MiB 上限，sync + async reactor）；`http.parse_multipart` UTF-8 文本解析（RFC 2046 boundary、`filename*` RFC 5987、obs-fold、拒绝 header CTL）；`stream.fold` VM、`json.get_path*`、`toml.decode`、`toml.encode` 性能优化；2 个 INI 往返修复；`vis lint --fix` 删除单行 L003；`vis-state-check` 冻结常量检查。非目标：二进制 multipart、`get_bytes*` status/headers、TLS/HTTP2 服务器、`Future`/`Iterator`/`Decimal`/`@json`/`@cfg`、labeled break、std named/default 参数、coherence/orphan、插件 bytes streaming、DAP/coverage、ViShell job control；未运行 soak 24h。详见 [`../vi/nang-cap-0.15-len-0.16.md`](../vi/nang-cap-0.15-len-0.16.md)。


## `v0.14.0` 新增内容（2026-12-19 发布）

`v0.14.0` 是**增量**版本（`ST-1393`、`VD-1010`/`VD-1011`），聚焦一等时间类型、IANA/DST 时区和 TOML local date-time。未删除或更改现有 API（`API-STD` 从 502 增至 **34 个模块、565 个函数**；`565 = 248 Result + 64 Option + 253 非通道`；`API-CODES` 保持 59）。

- **七个一等内置类型**（`Value::Time(Rc<TimeValue>)`，`Value` 仍 32B）：`Instant`（UTC 纪元毫秒）、`DateTime`（instant + 固定偏移 ±23:59）、`TimeZone`（`Utc`/固定偏移/IANA 名称）、`ZonedDateTime`（instant + `TimeZone` + 当前偏移）、`PlainDate`、`PlainTime`、`PlainDateTime`（无时区民用日期时间）。毫秒精度，前推格里高利历年份 `0000..=9999`，`==`/`!=`、`cmp`/`hash`、`show`/`str`（规范化格式），worker 发送用 `SendValue::Time`；类型赋值错误静态报 `VS0412`。`PlainDateTime.epoch_ms()`/`from_ms()` 将民用时间视为 UTC；`DateTime` 不保留 `-00:00` 的符号。
- **`std/time` 新增 63 个函数**（22 → 85）：`Instant` 6、`DateTime` 10、`TimeZone` 6、`ZonedDateTime` 13、`PlainDate` 9、`PlainTime` 8、`PlainDateTime` 11。`time_method_alias` 提供短方法语法糖（`d.format()`、`i.epoch_ms()`、`zdt.format()`、`pd.add_days(1)`、`p.in_zone(z, "reject")` 等），类型检查与运行时一致；完整 `time.*` 调用保持可用。
- **显式 DST gap/fold 策略**：`zoned_from_plain(pdt, zone, policy)`（及 `pdt.in_zone(zone, policy)`）接收 `reject|earlier|later|compatible`。**gap**（春季前跳不存在的本地时间）：`reject` ⇒ `Err`，`earlier` = 最早 instant，`later`/`compatible` = 最晚 instant。**fold**（秋季回拨重复的本地时间）：`reject` ⇒ `Err`，`earlier`/`compatible` = 最早 instant，`later` = 最晚 instant。`zoned_start_of_day` 使用 `compatible`。
- **IANA tzdb 提供者**：优先 `/usr/share/zoneinfo`，可由 `VIS_TZDIR` 再 `TZDIR`（绝对路径）覆盖，校验 TZif v1–v4，按线程缓存 32 项。原生目标在系统提供者缺失/失败时使用 **33 个常用 IANA 时区的内置回退**（面向 Windows/精简环境）。WASM 不内置该表（保持 gzip 1.90 MiB 预算，超过 1.80 MiB 警告；`ST-1403` 当前 1,335,798 B）：使用 UTC、固定偏移或 `VIS_TZDIR`；缺少 tzdb ⇒ `Err`。
- **TOML local date/time/local date-time**：`std/toml` 将 local date-time（`1979-05-27T07:32:00`，空格规范化为 `T`）、local date（`1979-05-27`）、local time（`07:32:00`）decode/encode 为 `Json.Str` 中的规范字符串，最多保留 9 位小数；合法日期时间字符串 encode 时不加引号。

**`v0.14.0` 如实限制**：并非完整 Temporal（仅 7 个类型、毫秒、年份 `0000..=9999`、仅格里高利历、新型无自定义格式串）；`PlainDateTime.epoch_ms()`/`from_ms()` 为视为 UTC 的民用时间；`DateTime` 不保留 `-00:00`；TZif 解析仍是子集（POSIX TZ footer 基本支持）；内置回退仅原生 33 个时区；WASM 无 tzdb 时返回 `Err`；`sleep_ms` 仍为同步。`KE-HOACH-0.14.0.md` 中更广泛的加固/并发/HTTP/插件运行时项目不属于本版本；本版本未运行 soak 24h/fuzz 8h；未打 `1.0.0` 标签。详见 [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md)。

- **历史：截至 `v0.15.0`/`v0.16.0` 的新增（`ST-1418`、0.15-2B）**: `std/sync` 增加 14 个函数——`AtomicInt`/`AtomicBool`（`new/load/store/add/sub/swap/cas`，`Ordering::SeqCst`；`store` 返回旧值）以及闭包作用域的 `Mutex`/`RwLock`/`Once`/`WaitGroup`/`Semaphore`（`mutex_new`/`mutex_with`、`rwlock_new`/`rwlock_read`/`rwlock_write`、`once_new`/`once_with`、`waitgroup_new`/`waitgroup_add`/`waitgroup_done`/`waitgroup_wait`、`semaphore_new`/`semaphore_available`/`semaphore_with`；trap 时 RAII 自动解锁、不污染、同线程重入返回 `Err`、回调 `Pending` 转为 trap、`once_with` 出错后重置可重试、semaphore 许可 RAII 归还且超时有限、`ST-1429` 新增 32 字节密钥的 BLAKE3 keyed `crypto.blake3_keyed`/`blake3_keyed_bytes`）。`v0.16.0`: **35 个模块、597 个函数**（`597 = 262 Result + 64 Option + 271 非通道`。`ST-1433` 新增 `http.sse(stream[str]) -> HttpResp`（分块 `text/event-stream`，逐事件惰性写入，`HEAD` 不拉取流）；`ST-1449` 新增 `http.parse_multipart(content_type, body) -> Result[list[map[str, str]], Error]`（RFC 2046 boundary + `Content-Disposition` form-data，仅文本部分，每部分 64 KiB 头/100 头、最多 1024 部分、每头 64 个参数、8 MiB body 上限；`ST-1461` 支持 `filename*` RFC 5987 UTF-8（优先于 `filename`）和 obs-fold 折行，二进制部分仍未支持）；`ST-1452` 新增 `http.get_bytes`/`http.get_bytes_timeout`（原始 `bytes`，仅 2xx，重定向最多 5 次，gzip，8 MiB 上限；async frame 也通过共享 reactor 状态机运行）。`ST-1482`新增 `http.request_bytes`/`http.request_bytes_timeout`（二进制请求体，对所有 HTTP 状态返回 `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}`，不跟随重定向，H1/H2 sync + async reactor）⇒ **599 个函数 / 35 个模块**（`599 = 264 Result + 64 Option + 271 非通道`）。限制：尚未实现 `Mutex[T]`/`try_with`。

## 历史：`v0.13.0` 新增内容（2026-12-19 发布）

- **`std/text`**（4 个函数）：`text.normalize(s, form)` 执行完整 Unicode 规范化（NFC/NFD/NFKC/NFKD，非法形式返回 `Err(Error)`）；`text.casefold(s)` 是完整 Unicode CaseFolding 的**近似**实现（Unicode 小写化加 `ß`/`ẞ` → `ss`、`ς` → `σ`；不合并 `ﬁ`/`ﬀ` 等连字及罕见兼容类）；`text.graphemes(s)` 是 UAX #29 的**近似**分割（组合标记、变体选择符、emoji 修饰符/标签、ZWJ、区域指示符国旗对、CRLF；已知限制包括 Hangul jamo、Indic conjunct 重排、特殊 keycap 与 GB9c，可能比标准 UAX #29 分出更多簇）；`text.word_count(s)` 按 Unicode 空白分词计数，不使用词法词典或断词规则。
- **`std/compress`**（9 个函数）：`compress.gzip_encode`/`gzip_decode`（RFC 1952；解码使用 `MultiGzDecoder`，接受串联的多个 gzip 成员）、`compress.zlib_encode`/`zlib_decode`（RFC 1950）、`compress.deflate_encode`/`deflate_decode`（原始 DEFLATE RFC 1951，自 `v0.20.0`），以及 `v0.21.0` 起新增的 `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level`（级别 0..=9，越界 ⇒ `Err(Error)`）作用于 `bytes`。为防 zip 炸弹，解压输出上限为 **64 MiB**（`COMPRESS_MAX_OUTPUT_BYTES`）；数据损坏或超限返回 `Err(Error)`，不会 panic。
- **`std/coll`**（5 个函数）：`coll.sorted_insert(xs, item)`、`coll.sorted_remove(xs, item)`、`coll.merge_sorted(a, b)` 返回 `Result[list[T], Error]`（列表未升序、出现 `NaN`、不可比较的值或超过列表上限 ⇒ `Err(Error)`；`merge_sorted` 稳定，相等元素先取 `a`）；`coll.rotate_left(xs, n)`/`coll.rotate_right(xs, n)` 返回 `list[T]`（按长度取模旋转，负 `n` 反向，空表 ⇒ `[]`，不会 panic）。
- **`std/testing`**（6 个函数）：`testing.assert_eq`、`assert_ne`、`assert_true`、`assert_false`、`assert_ok`、`assert_err` 返回 `Result[(), Error]`（成功为 `Ok(())`，失败返回数据 `Err(Error)`，**不 panic/trap**；消息以深度/长度上限安全格式化为紧凑形式）。
- **`std/shell`**（6 个纯函数，不执行 shell）：`shell.quote_posix`、`quote_windows`、`join_posix`、`join_windows`、`split_posix`、`split_windows` 均返回 `Result[..., Error]`，遇到 NUL ⇒ `Err`。POSIX 引用安全字符集为 `[A-Za-z0-9_@%+=:,./-]`；Windows 引用遵循 `CommandLineToArgvW`/MSVCRT（不是 `cmd.exe` 转义）；`split_posix` 不做展开/命令替换，也不处理续行/glob/`~`；`split_windows` 只按空格/制表符分割。
- **历史：现有模块在 `v0.13.0` 的新增**：`std/time` 新增 `parse_rfc3339`、`format_rfc3339`、`format_rfc3339_offset`、`add_ms`、`start_of_day`、`now_rfc3339`（必须带 `Z`/`±HH:MM` 偏移，最大 ±23:59；小数秒截断到毫秒；年份 `0000..=9999`；IANA 时区/DST 由 `zone_offset`/`format_rfc3339_zone` 提供（见下））；`std/net` 新增 `udp_bind`、`udp_local_addr`、`udp_send_to`、`udp_recv_from`、`udp_close`、`resolve`（UDP 句柄 `U<n>`，`max_bytes` 为 1..=65507，`timeout_ms = 0` 表示阻塞，非 UTF-8 ⇒ `Err`；`cap[Net]` 适用于 bind/send/resolve）；`std/crypto` 新增 `blake3(str) -> str` 与 `blake3_bytes(list[int]) -> Result[str, Error]`（32 字节 hex，纯 Rust；尚未提供 keyed/derive/XOF/SIMD）；`std/toml` 支持将 RFC 3339 offset date-time 解码/编码为规范化字符串（尚不支持 local date/time/local date-time）。
- **`std/time` 的 IANA 时区/DST**（2 个函数，`ST-1385`）：`time.zone_offset(ms, tz) -> Result[int, Error]` 返回 UTC 时刻 `ms` 的偏移（**分钟**：`Asia/Tokyo` 540，`America/New_York` 冬季 -300/夏季 -240，`UTC`/`utc` 为 0）；`time.format_rfc3339_zone(ms, tz) -> Result[str, Error]` 输出 `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM`（UTC 输出 `+00:00`、不输出 `Z`，正确处理日期/闰年，超出 `0000..=9999` ⇒ `Err`）。Provider 从 `/usr/share/zoneinfo` 或 `VIS_TZDIR`/`TZDIR`（必须绝对路径）读取 TZif v1–v4，优先 64 位块，拒绝 traversal/symlink/>1 MiB，按线程缓存最多 32 项；缺 tzdb/Windows/WASI ⇒ `Err`，`UTC`/`utc` 始终可用；`--interp`≡VM。POSIX TZ footer 仅基本支持（未知 footer 回退到最后一个 transition/type 0，首个 transition 前用 type 0，LMT 奇数秒截断到分钟）。当时（`v0.13.0`）尚未有一等类型 `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime`，`std/toml` 的 local date/time 也尚不支持（已在 `v0.14.0` 加入，历史）。
- **惰性 `stream[T]` adapter**（`ST-1386`、`ST-1415`，共 **22** 个方法）：惰性 `flat_map(fn(T) -> list[U] | stream[U])`（嵌套 stream 惰性展平，`ST-1423`）、`take_while(fn(T) -> bool)`、`drop_while(fn(T) -> bool)`、`enumerate()`（与 `list.enumerate` 相同的 `tuple[int, T]` 对）、`chain(stream|list)`、`zip(stream|list)`；消费 `fold(init, fn(acc, x))`、`any(fn)`、`all(fn)`、`find(fn) -> T?`、`last() -> T?`、`nth(int) -> T?`、`try_collect() -> Result[list[T], E]`、`try_for_each(fn(T) -> ()) -> Result[(), E]`（作用于 `stream[Result[T,E]]`，遇 `Err` 提前停止且不再拉取）。类型检查校验回调/arity/类型（`VS0412`/`VS0401`），interp≡VM，GC 处理新 op，`Value` 仍为 32B。限制：尚无 `Iterator[T]` trait/`Iterable`/`.lazy()`/`for await`；`try_*` 只捕获元素 `Err`（源错误仍 trap）；自 `ST-1409` 起，`zip` 会估算 List/Set/Range 流水线的剩余长度并优先拉取较短一侧，可估算时不再从较长侧多拉元素（无法估算时仍可能多拉 1 个元素）。
- **`Default`/`Ord`/`Hash` derives**（`ST-1388`）：具体与泛型 `type`/`enum` 支持 `derives Default, Ord, Hash`；`T.default()`/`T.default[int]()` 构造默认值（primitive 0/false/""/…、空容器、`None`、`Result` 优先 `Ok(default T)`、record 全字段、enum 选择首个可构造 variant；无 `#[default]`；嵌套泛型字段 instantiation 未深入分析）；`Ord` 生成 `cmp(self, other) -> int`（-1/0/1，按字段/variant 声明顺序字典序，支持 list/set/map/Option/Result/record/enum 嵌套）；`Hash` 生成 `hash(self) -> int`（FNV-1a 64-bit，返回非负 63 位 int，set/map 不依赖插入顺序）；提供通用 `x.cmp(y)`/`x.hash()` 与约束 `[T: Ord]`/`[T: Hash]`，用户 `impl` 优先。`float`/`fn`/不支持类型在 `Ord`/`Hash` 报 `VS0403`（`t0628`/`t0629`），`Default` 用 `t0630`/`t0631`（`t0627` 是 `cap[Env] @` 的消息，不用于 derive）；未知 derive 仍被拒绝。
- **Profiler 子集**（`ST-1390`）：`vis run --profile <file>`/`--profile=<file>` 在运行时结束后写入单行 JSON（`schema_version`、`engine`、`steps`、`elapsed_us`、`exit_code`、`stdout_bytes`、`stderr_bytes`、`functions[{name,calls}]` 按字节序，lambda 为 `<lambda>`，去除模块/`$async` 前缀）；不可与 `--dry`/`--dump-bytecode`/`--dump-deps` 同用，运行时之前的错误不写文件，不改变程序 stdout/stderr/exit；自 `ST-1398` 起：把 worker（`--workers > 1`）和 async 入口（`async fn main`）调用计入 `functions`；不含 debugger DAP/coverage lcov。

- **历史：`v0.13.0` 中的能力强制与插件 ABI**：在严格能力模式（默认 `--strict-caps`，或程序声明了任意 cap）下强制实施 `cap[Env]`/`cap[Term]`：`env.get`/`has`/`get_or`/`require` 需要匹配的 `cap[Env]`（`@ "NAME"` 允许列表，或裸写/`@ "*"` 允许所有变量），`env.vars` 仅返回允许的变量，`std/term.*` 与 `io.is_tty`/`io.read_line`/`io.read_stdin` 需要 `cap[Term]`；缺失时以 `VS0604` trap，消息仅列出变量名。`env.parse`、`io.eprint`/`eprintln`、`print`/stdout、`std/log` 不需要 `cap[Term]`。插件 ABI 现为 `VIS_PLUGIN_ABI_V3 = 3`（兼容 V1/V2；manifest v3 支持 `timeout_ms`/`memory_max`/`fuel`；`fuel` 已解析但尚未在运行时强制，`memory_max` 仅做静态检查，bytes streaming 尚未实现，WASI 仍只授予 `cap[Dir]`）。

模块按 `std/...` 命名空间分组：参数、集合、字符串、
数字、时间、IO、文件系统、网络、进程、SQLite、JSON/TOML、
正则表达式、加密辅助函数等。可能失败的函数返回
`Result[T, Error]`。自 `ST-1417` 起，内置 `Error` 记录还带有机器可读的 `kind: str` 与 `code: str`
字段（默认 `"error"`/`""`，旧的 3 字段写法仍有效），`Result.context` 会继承源 `Error` 的 `kind`/`code`。

## 内置方法

`Option` 与 `Result` 共享一个 23 方法核心——`map`、`and_then`、
`unwrap_or`、`ok_or`、`context`、……——因此缺失与失败无需
`null` 或异常即可组合。列表、字符串、映射、集合、流与字节各有
其内置方法：

```vis
let xs = [1, 2, 3, 4]
print(xs.map(x => x * x).filter(x => x > 5).sum())
print("  hello  ".trim().upper())
```

```vis
let name: str? = Some("An")
print(name.unwrap_or("朋友"))
```

## 读取输入

```vis
use std/io

io.eprint("你的名字？ ")
let name = match io.read_line():
    Ok(s): s.trim()
    Err(e): "朋友"
print("你好，{name}！")
```

在 Web 上，改为在 playground 的输入框中输入；每一行
对应一次 `io.read_line()` 调用。
