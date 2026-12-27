<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Standard library overview

[Tiếng Việt](../README.md) · **English** · [日本語](../ja/stdlib-overview.md) · [简体中文](../zh/stdlib-overview.md) · [한국어](../ko/stdlib-overview.md)

As of `main` (`v0.90.0`, 2026-12-26: **665 functions across 35 modules**; historical `v0.61.0`: 665 functions across 35 modules, `v0.55.0`: 665 functions across 35 modules, `v0.52.0`: 665 functions across 35 modules, `v0.49.0`: 665 functions across 35 modules, `v0.48.0`: 665 functions across 35 modules, `v0.47.0`: 665 functions across 35 modules, `v0.46.0`: 665 functions across 35 modules, `v0.45.0`: 665 functions across 35 modules, `v0.44.0`: 665 functions across 35 modules, `v0.43.0`: 665 functions across 35 modules, `v0.42.0`: 663 functions across 35 modules, `v0.41.0`: 661 functions across 35 modules, `v0.40.0`: 657 functions across 35 modules, `v0.39.0`: 654 functions across 35 modules, `v0.38.0`: 648 functions across 35 modules, `v0.37.0`: 643 functions across 35 modules, `v0.36.0`: 642 functions across 35 modules, `v0.35.0`: 641 functions across 35 modules, `v0.34.0`: 640 functions across 35 modules, `v0.33.0`: 639 functions across 35 modules, `v0.32.0`: 637 functions across 35 modules, `v0.31.0`: 635 functions across 35 modules, `v0.30.0`: 632 functions across 35 modules, `v0.29.0`: 630 functions across 35 modules, `v0.28.0`: 627 functions across 35 modules, `v0.27.0`: 624 functions across 35 modules, `v0.26.0`: 621 functions across 35 modules, `v0.25.0`: 618 functions across 35 modules, `v0.24.0`: 615 functions across 35 modules, `v0.23.0`: 612 functions across 35 modules, `v0.22.0`: 610 functions across 35 modules, `v0.21.0`: 608 functions across 35 modules, `v0.20.0`: 605 functions across 35 modules, `v0.19.0`: 603 functions across 35 modules, `v0.18.0`: 601 functions across 35 modules; `v0.17.0`: 599 functions across 35 modules; `v0.16.0`: 597 functions across 35 modules; `v0.15.0`: 594 functions across 35 modules; `v0.14.0`: 565/34; `v0.13.0`: 502/34; `v0.12.0`: 461/29): the current surface comprises **665 functions across 35 modules** (`665 = 273 Result + 70 Option + 322 non-channel`). Release `v0.7.0` froze the public API at 457 functions/29 modules; `v0.8.0` adds `proc.spawn_with`, `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes` and removes `path.is_abs` (use `path.is_absolute`). The complete signature list is generated into `agent/API-STD.txt` in the repository; the web [reference page](https://viscript.vifast.org/guide/reference) renders the same data with a filter interface.

## Unreleased on `main` after `ST-1703` (towards `v0.90.0`)

Architecture & performance extended `bytes` fast path (`eq_ignore_ascii_case`/`strip_prefix`/`strip_suffix`/`remove_prefix`/`remove_suffix` in `bytes_contains_nhanh`; `to_ascii_lowercase`/`to_ascii_uppercase` in `coll_nhanh`; `VD-1204`, `ADR-121`). Test `st1703_bytes_affix_nhanh`; `vis-interp --lib` 36/36; A/B release binary 21 interp pairs (\`taskset -c 3\`): bytesaffix 293→148 ms (−49.49%, 145 ms), strreplace −3.57% (2 ms), collops +4.55% (3 ms), strmisc +2.11% (2 ms), strsplit −1.68% (3 ms), strlookup +1.35% (3 ms), listmap +1.17% (2 ms), bytesidx +0.89% (1 ms), bytesops 0.00%, strparse −1.32% (2 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts 0.00%, strends −1.82% (1 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 −1.11% (4 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +2.99% (2 ms), opt-bench −4.17% (1 ms), mapbench 0.00%, stdout matches. `API-STD = 665/35` unchanged; no `vis migrate`.

## Historical: `v0.89.0` (released 2026-12-26)

Architecture & performance two-argument `str.replace`/`replace_first`/`replace_last` fast path via `str_thay_nhanh` (`goi_ham_str.rs`, called from `eval_call`; `from`/`to` evaluated once, `replace` non-overlapping, `from` empty per Rust, `STR_MAX_BYTES` check like `kiem_ket_thay` with fallback to `builtin::method`; `VD-1202`, `ADR-120`). Test `st1700_str_replace_nhanh`; `vis-interp --lib` 35/35; A/B release binary 21 interp pairs (\`taskset -c 3\`): strreplace 123→56 ms (−54.47%, 67 ms), collops −2.94% (2 ms), strmisc −1.04% (1 ms), strsplit +1.13% (2 ms), strlookup −0.89% (2 ms), listmap −1.14% (2 ms), bytesidx 0.00%, bytesops −1.35% (1 ms), strparse +2.01% (3 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims +2.22% (1 ms), strpreds/strascii 0.00%, strstarts −1.82% (1 ms), strends/strcontains 0.00%, listbench47 +0.93% (1 ms), showbench46 +0.82% (3 ms layout), pushbench −1.27% (1 ms), setaddbench −2.50% (1 ms), mapinsbench −4.29% (3 ms), opt-bench/mapbench 0.00%, stdout matches. `API-STD = 665/35` unchanged; no `vis migrate`.

## Historical: `v0.88.0` (released 2026-12-26)

Architecture & performance no-argument fast path for `map.keys`/`map.values`, `list.reverse` (CoW), `bytes.hex`/`bytes.list`/`bytes.reverse` via helper `coll_nhanh` (`goi_ham_coll.rs`, called from `eval_call`; `VD-1200`, `ADR-119`). Test `st1697_coll_nhanh`; `vis-interp --lib` 34/34; A/B release binary 21 interp pairs (\`taskset -c 3\`): collops 137→68 ms (−50.36%, 69 ms), strmisc +1.04% (1 ms), strsplit −1.13% (2 ms), strlookup +1.36% (3 ms), listmap −1.70% (3 ms), bytesidx +2.80% (3 ms), bytesops +1.37% (1 ms), strparse +1.38% (2 ms), strmeta +2.33% (1 ms), strupplow +1.92% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii 0.00%, strstarts −1.82% (1 ms), strends −1.79% (1 ms), strcontains −3.09% (3 ms), listbench47 −0.93% (1 ms), showbench46 −2.20% (8 ms layout), pushbench +3.95% (3 ms), setaddbench +2.56% (1 ms), mapinsbench +2.99% (2 ms), opt-bench/mapbench 0.00%, stdout matches. `API-STD = 665/35` unchanged; no `vis migrate`.

## Historical: `v0.87.0` (released 2026-12-26)

Architecture & performance consolidated `str` fast path in `goi_ham_str.rs` plus `split` (empty sep splits scalars per VS), `trim_matches`/`trim_start_matches`/`trim_end_matches` (scalar set), `lines`, `split_whitespace` (`VD-1198`, `ADR-118`). Test `st1694_str_split_trim_matches_nhanh`; `vis-interp --lib` 33/33; A/B release binary 21 interp pairs (\`taskset -c 3\`): strmisc 204→97 ms (−52.45%, 107 ms), strsplit +2.91% (5 ms), strlookup +2.14% (5 ms), listmap +2.38% (4 ms), bytesidx +0.94% (1 ms), bytesops −1.35% (1 ms), strparse +2.10% (3 ms), strmeta −2.22% (1 ms), strupplow/strtrims/strpreds/strascii/strstarts/strends 0.00%, strcontains +1.09% (1 ms), listbench47 0.00%, showbench46 −1.11% (4 ms layout), pushbench +1.23% (1 ms), setaddbench/mapinsbench/mapbench 0.00%, opt-bench −4.17% (1 ms), stdout matches. `API-STD = 665/35` unchanged; no `vis migrate`.

## Historical: `v0.86.0` (released 2026-12-26)

Architecture & performance extended single-argument `str` fast path (`remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches`) via `str_nhanh` (body in `goi_ham_str.rs`, called from `eval_call`; argument evaluated once, non-matching remove returns original string, split once returns exactly 2 parts, non-overlapping matches with Rust-compatible empty needle; `VD-1196`, `ADR-117`). Test `st1691_str_split_nhanh`; `vis-interp --lib` 32/32; A/B release binary 21 interp pairs (\`taskset -c 3\`): strsplit 281→174 ms (−38.08%, 107 ms), strlookup 0.00%, listmap −1.75% (3 ms), bytesidx −0.93% (1 ms), bytesops +1.37% (1 ms), strparse −2.05% (3 ms), strmeta −2.33% (1 ms), strupplow/strtrims/strpreds 0.00%, strascii +2.17% (1 ms), strstarts 0.00%, strends +5.26% (3 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 +0.57% (2 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +1.54% (1 ms), opt-bench/mapbench 0.00%, stdout matches. `API-STD = 665/35` unchanged; no `vis migrate`.

## Historical: `v0.85.0` (released 2026-12-26)

Architecture & performance extended single-argument `str` fast path (`contains`/`starts_with`/`ends_with`/`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix`) via `str_nhanh` (body in `goi_ham_str.rs`, called from `eval_call`; argument evaluated once, Unicode scalar find/rfind, Rust-compatible empty needle, strip Option; `VD-1194`, `ADR-116`). Test `st1688_str_find_nhanh`; `vis-interp --lib` 31/31; A/B release binary 21 interp pairs (\`taskset -c 3\`): strlookup 330→216 ms (−34.55%, 114 ms), listmap −1.62% (3 ms), bytesidx −0.86% (1 ms), bytesops 0.00%, strparse 0.00%, strmeta −4.17% (2 ms), strupplow −1.96% (1 ms), strtrims −2.22% (1 ms), strpreds/strascii 0.00%, strstarts +1.85% (1 ms), strends 0.00%, strcontains +1.10% (1 ms), listbench47 −0.93% (1 ms), showbench46 −1.67% (6 ms layout), pushbench/setaddbench 0.00%, mapinsbench −1.49% (1 ms), opt-bench −3.85% (1 ms), mapbench 0.00%, stdout matches. `API-STD = 665/35` unchanged; no `vis migrate`.

## Historical: `v0.84.0` (released 2026-12-26)

Architecture & performance fast path for one-argument `list.contains`/`index_of`/`last_index_of` (`list_tim_nhanh` in `goi_ham_list.rs`), `map.contains_key` (extended `map_get_has_nhanh`) and `bytes.get(i)` (`bytes_get_nhanh` in `goi_ham_bytes.rs`) in the interpreter (`eval_call`; argument evaluated once, structural `eq`, negative/out-of-range ⇒ None; `VD-1192`, `ADR-115`). Test `st1685_list_map_lookup_nhanh`; `vis-interp --lib` 30/30; A/B release binary 21 interp pairs (\`taskset -c 3\`): listmap 276→173 ms (−37.32%, 103 ms), bytesidx −0.93% (1 ms), bytesops 0.00%, strparse −0.68% (1 ms), strmeta 0.00%, strupplow +2.00% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts/strends/strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 +1.63% (6 ms layout), pushbench −1.32% (1 ms), setaddbench/mapinsbench/opt-bench/mapbench 0.00%, stdout matches. `API-STD = 665/35` unchanged; no `vis migrate`.

## Historical: `v0.83.0` (released 2026-12-26)

Architecture & performance fast path for four more single-argument `bytes` methods (`index_of`, `count`, `find_ignore_ascii_case`, `count_ignore_ascii_case`) in helper `bytes_contains_nhanh` (body in `goi_ham_bytes.rs`, called from `eval_call`; `VD-1190`, `ADR-114`, no API/ABI change, no `vis migrate`): argument evaluated once, empty needle `contains` true, case variants use `eq_ignore_ascii_case`; removes two R5c `format!` + `Vec` args + dispatch; test `st1682_bytes_idx_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): bytesidx 187→108 ms (−42.25%, 79 ms), bytesops +1.35% (1 ms), strparse +1.35% (1 ms), strmeta/strupplow/strtrims/strpreds/strascii/strstarts/strends/push/setadd/mapins 0.00%, strcontains +1.10% (1 ms), list +0.94% (1 ms), show +1.39% (5 ms layout), opt +4.17% (1 ms), map −5.00% (1 ms), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.82-bidx-0.83.md`](../vi/nang-cap-0.82-bidx-0.83.md).

## Historical: `v0.82.0` (released 2026-12-26)

Architecture & performance fast path for six single-argument `bytes` predicates (`starts_with`, `ends_with`, `contains`, `starts_with_ignore_ascii_case`, `ends_with_ignore_ascii_case`, `contains_ignore_ascii_case`) via helper `bytes_contains_nhanh` (body in `goi_ham_bytes.rs`, called from `eval_call`; `VD-1188`, `ADR-113`, no API/ABI change, no `vis migrate`): argument evaluated once, empty needle `contains` true, case variants use `eq_ignore_ascii_case`; removes two R5c `format!` + `Vec` args + dispatch; test `st1679_bytes_pred_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): bytesops 194→75 ms (−61.34%, 119 ms), strparse +0.68% (1 ms), strmeta +2.27% (1 ms), strupplow +1.92% (1 ms), strtrims −2.13% (1 ms), strpreds/strascii/strstarts/strcontains/push/setadd/map 0.00%, strends +5.36% (3 ms), list −0.93% (1 ms), show +1.08% (4 ms layout), mapins +1.43% (1 ms), opt +4.00% (1 ms), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.81-bytes-0.82.md`](../vi/nang-cap-0.81-bytes-0.82.md).

## Historical: `v0.81.0` (released 2026-12-26)

Architecture & performance fast path for zero-argument `str.parse_int`/`str.parse_float`/`str.parse_bool` via helper `str_parse_nhanh` in `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`, `VD-1186`, `ADR-112`, no API/ABI change, no `vis migrate`): `Option` từ `parse::<i64>()`, `f64` hữu hạn và bool `true`/`false`; removes two R5c `format!` + `Vec` args + dispatch; test `st1676_str_parse_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): strparse 220→154 ms (−30.00%, 66 ms), strmeta −2.33% (1 ms), strupplow +2.00% (1 ms), strtrims/strpreds/strstarts/list/setadd/opt/map 0.00%, strascii +2.22% (1 ms), strends −1.79% (1 ms), strcontains +4.21% (4 ms bimodal; rerun 0.00%), show +1.65% (6 ms layout), push −1.30% (1 ms), mapins −2.94% (2 ms), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.80-parse-0.81.md`](../vi/nang-cap-0.80-parse-0.81.md).

## Historical: `v0.80.0` (released 2026-12-26)

Architecture & performance fast path for zero-argument `str.byte_len`/`str.char_count`/`str.reverse` via helper `str_meta_nhanh` in `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`, `VD-1184`, `ADR-111`, no API/ABI change, no `vis migrate`): `s.len()`/`s.chars().count()`/`s.chars().rev().collect()`; removes two R5c `format!` + `Vec` args + dispatch; test `st1673_str_meta_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): strmeta 130→43 ms (−66.92%, 87 ms), strupplow +2.00% (1 ms), strtrims +2.08% (1 ms), strpreds −2.13% (1 ms), strascii/strstarts/strends/strcontains 0.00%, list −1.80% (2 ms), show −1.57% (6 ms layout), push 0.00%, setadd −2.44% (1 ms), mapins −1.39% (1 ms), opt/map 0.00%, stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.79-meta-0.80.md`](../vi/nang-cap-0.79-meta-0.80.md).

## Historical: `v0.79.0` (released 2026-12-26)

Architecture & performance fast path for zero-argument `str.upper`/`str.lower` via helper `str_case_nhanh` in `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`, `VD-1182`, `ADR-110`, no API/ABI change, no `vis migrate`): Unicode `to_uppercase`/`to_lowercase`; over `STR_MAX_BYTES` falls back to `builtin::method` preserving trap; removes two R5c `format!` + `Vec` args + dispatch; test `st1670_str_case_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): strupplow 56→50 ms (−10.71%, 6 ms), strtrims −2.13% (1 ms), strpreds/strascii/strends/list/push/setadd/map 0.00%, strstarts +1.85% (1 ms), strcontains −1.05% (1 ms), show −1.64% (6 ms layout), mapins +3.03% (2 ms), opt +4.35% (1 ms), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.78-upper-0.79.md`](../vi/nang-cap-0.78-upper-0.79.md).

## Historical: `v0.78.0` (released 2026-12-26)

Architecture & performance fast path for zero-argument `str.trim`/`trim_start`/`trim_end` via helper `str_trim_nhanh` in `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`, `VD-1180`, `ADR-109`, no API/ABI change, no `vis migrate`): Rust `str::trim*` Unicode semantics; when no byte is trimmed (`t.len() == s.len()`) returns `recv` without allocating a `String`; removes two R5c `format!` + `Vec` args + dispatch; test `st1667_str_trim_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): strtrims 107→50 ms (−53.27%; rerun 99→47 ms −52.53%), strpreds +2.27% (1 ms), strascii 0.00%, strstarts/strends +1.85% (1 ms), strcontains +1.05% (1 ms), list −1.80% (2 ms), show +1.08% (4 ms layout), push/setadd/opt/map 0.00%, mapins +1.49% (1 ms), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.77-trim-0.78.md`](../vi/nang-cap-0.77-trim-0.78.md).

## Historical: `v0.77.0` (released 2026-12-26)

Architecture & performance fast path for seven zero-argument `str` predicates (`is_ascii`, `is_ascii_digit`, `is_ascii_alphabetic`, `is_ascii_alphanumeric`, `is_ascii_whitespace`, `is_alphabetic`, `is_blank`) via grouped helper `str_pred_nhanh` in `eval_call` (`crates/vis-interp/src/interp/goi_ham.rs`, `VD-1178`, `ADR-108`, no API/ABI change, no `vis migrate`): removes two R5c `format!` + `Vec` args + dispatch; preserves stdlib contracts (empty: `is_ascii`/`is_blank` true, four `is_ascii_*` false; Unicode `is_alphabetic`); test `st1664_str_pred_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): strpreds 121→43 ms (−64.46%), strascii/strstarts/strends 0.00%, strcontains bimodal first 94→99 (+5.32%, rerun 91→92 +1.10%, rerun3 91→91 0.00%), list 107→107 0.00%, show 363→367 (+1.10%, 4 ms layout, rerun +0.55%), push 76→75 (−1.32%, 1 ms), setadd 38→38 0.00%, mapins 68→67 (−1.47%, 1 ms), opt/map 0.00%, stdout matches; strcontains reruns +1.10% (1 ms) / 0.00%, show rerun +0.55% (2 ms). `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.76-pred-0.77.md`](../vi/nang-cap-0.76-pred-0.77.md).

## Historical: `v0.76.0` (released 2026-12-26)

Architecture & performance fast path for zero-argument `str.is_ascii()` (`eval_call` branch, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1176`, `ADR-107`, no API/ABI change, no `vis migrate`): `Str` receiver, `name == "is_ascii"`, no args, no named → returns `Bool(s.is_ascii())`; removes two R5c `format!` + `Vec` args + dispatch; test `st1661_str_is_ascii_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): strascii 97→45 ms (−53,61%), strstarts/strends 0,00%, strcontains 92→91 (−1,09%, 1 ms), list 110→111 (+0,91%, 1 ms), show 363→368 (+1,38%, 5 ms layout), push 0,00%, setadd 38→37 (−2,63%, 1 ms), mapins/opt/map 0,00%, stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.75-isascii-0.76.md`](../vi/nang-cap-0.75-isascii-0.76.md).

## Historical: `v0.75.0` (released 2026-12-26)

Architecture & performance fast path for single-argument `str.starts_with`/`str.ends_with` (`eval_call` helper `#[inline(never)] str_contains_nhanh` extended with `name`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1174`, `ADR-106`, no API/ABI change, no `vis migrate`): evaluates the argument once, returns `Bool`, wrong types fall back to `builtin::method` preserving traps; removes two R5c `format!` + `Vec` args; test `st1658_str_starts_ends_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): {AB}, stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.74-prefix-0.75.md`](../vi/nang-cap-0.74-prefix-0.75.md).

## Historical: `v0.74.0` (released 2026-12-26)

Architecture & performance fast path for single-argument `str.contains(sub)` (`eval_call` helper `#[inline(never)] str_contains_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1172`, `ADR-105`, no API/ABI change, no `vis migrate`): for a `Str` receiver, `name == "contains"`, one positional non-named argument, evaluates the argument once, returns `Bool(s.contains(sub))`; wrong types fall back to `builtin::method` preserving traps; test `st1655_str_contains_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): strcontains 107→92 ms (−14.02%), strupper 59→60 ms (+1.69%, 1 ms), listbench47 0.00%, showbench46 rerun 0.00% (first run +6.41% layout/bimodal — reported honestly), push/setadd/setrm/mapbench 0.00%, mapinsbench −10.47% layout, opt-bench +3.70% (1 ms noise), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.73-contains-0.74.md`](../vi/nang-cap-0.73-contains-0.74.md).

## Historical: `v0.73.0` (released 2026-12-26)

Architecture & performance O(1) `sig_of(std/*)` lookup via `StdId::from_name` (`crates/vis-hir/src/stdlib/api.rs`, `VD-1170`, `ADR-104`, no API/ABI change, no `vis migrate`): replaces the linear `FUNCS.iter().find` scan of 665 entries with `StdId::from_name(name).map(|id| &FUNCS[id.index()])`; same result, VM unchanged; test `st1652_sig_of_tra_nhanh`; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): mapinsbench 132→65 ms (−50.76%), maprmbench 162→79 ms (−51.23%), setaddbench 42→38 ms (−9.52%, 4 ms), setrmbench 50→43 ms (−14.00%, 7 ms), listbench47 108→107 ms (−0.93%, 1 ms), showbench46 365→359 ms (−1.64%, 6 ms), pushbench 76→76 ms (0.00%), opt-bench 23→23 ms (0.00%), mapbench 19→19 ms (0.00%), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.72-std-lookup-0.73.md`](../vi/nang-cap-0.72-std-lookup-0.73.md).

## Historical: `v0.72.0` (released 2026-12-26)

Architecture & performance fast path for single-argument `set.add(v)`/`set.remove(v)` (`eval_call` helper `#[inline(never)] set_add_remove_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1168`, `ADR-103`, no API/ABI change, no `vis migrate`): for a `Set` receiver with one positional non-named argument and name `add|remove`, evaluates the argument once, calls `tach_o` when `gan` matches the target var, then `Rc::make_mut(&mut rc).insert(arg)` / `.remove(&arg)`; other shapes fall back to `builtin::method`; test `st1649_set_add_remove_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): setaddbench 41→37 ms (−9.76%), setrmbench 47→39 ms (−17.02%), pushbench 76→76 ms (0.00%), listbench47 111→110 ms (−0.90%, 1 ms), showbench46 357→362 ms (+1.40%, 5 ms layout — reported honestly), opt-bench 23→23 ms (0.00%), mapbench 19→19 ms (0.00%), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.71-set-add-0.72.md`](../vi/nang-cap-0.71-set-add-0.72.md).

## Historical: `v0.71.0` (released 2026-12-26)

Architecture & performance fast path for single-argument `list.push(v)` (`eval_call` helper `#[inline(never)] list_push_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1166`, `ADR-102`, no API/ABI change, no `vis migrate`): for a `List` receiver with `name == "push"`, `push_depth == 0`, one positional non-named argument, evaluates the argument once, mutates via `Rc::make_mut(rc).push(arg)` (correct CoW), preserves standalone `var` writeback, returns `Value::List`; other shapes fall back to `builtin::method`; test `st1646_list_push_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): pushbench 94→77 ms (−18.09%), listbench47 108→106 ms (−1.85%, 2 ms), showbench46 361→358 ms (−0.83%, 3 ms), opt-bench 24→24 ms (0.00%), mapbench 19→19 ms (0.00%), callbench 315→326 ms (+3.49%, 11 ms layout/bimodal — reported honestly; rerun +0.33%), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.70-push-0.71.md`](../vi/nang-cap-0.70-push-0.71.md).

## Historical: `v0.70.0` (released 2026-12-26)

Architecture & performance temporary `Vec` pools for named-function calls `call_hfn_than` (`truoc_pool: Vec<Vec<u32>>`, `old_pool: Vec<Vec<(u32, Option<Value>)>>` at the end of `Interp`, `crates/vis-interp/src/interp.rs` + `goi_ham.rs`, `VD-1164`, `ADR-101`, no API/ABI change, no `vis migrate`): reuses `old`/`truoc` buffers and replaces the per-call SipHash `HashSet` with a reusable linear `Vec<u32>` keeping the same key set; nested calls take other pooled buffers; test `st1643_pool_goi_ham_don_bien_cuc_bo`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): callbench 402→307 ms (−23.63%), listbench47 108→108 ms (0.00%), showbench46 356→361 ms (+1.40%, 5 ms layout — reported honestly), opt-bench 23→23 ms (0.00%), mapbench 19→19 ms (0.00%), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.69-pool-0.70.md`](../vi/nang-cap-0.69-pool-0.70.md).

## Historical: `v0.69.0` (released 2026-12-26)

Architecture & performance fast path for single-argument `set.union/intersect/diff` and shared `set` helper (`eval_call` helper `#[inline(never)] set_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1162`, `ADR-100`, no API/ABI change, no `vis migrate`): for `Set` receiver + one non-named argument, `has` returns `Bool`, the three set ops use `union_voi`/`loc_giu` and return a new `Set`, other shapes fall back to `builtin::method`, matching the VM; test `st1640_set_ops_nhanh`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): setopsbench 34→32 ms (−5.88%), listbench47 116→115 ms (−0.86%, 1 ms), showbench46 355→358 ms (+0.85%, 3 ms — reported honestly), opt-bench 24→23 ms (−4.17%, 1 ms noise), mapbench 19→19 ms (0.00%), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.68-set-0.69.md`](../vi/nang-cap-0.68-set-0.69.md).

## Historical: `v0.68.0` (released 2026-12-26)

Architecture & performance fast path for single-argument `set.has(k)` (`eval_call` helper `#[inline(never)] set_has_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1160`, `ADR-099`, no API/ABI change, no `vis migrate`): evaluates the key once and returns `Bool` for `Set`, skipping `builtin::method` dispatch and argument `Vec`; other types/arguments use the old path, matching VM; test covers present/missing keys; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): sethasbench 51→49 ms (−3.92%), listbench47 110→110 ms (0.00%), showbench46 365→360 ms (−1.37% (noise/layout)), opt-bench 23→23 ms (0.00%), mapbench 19→19 ms (0.00%), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.67-len-0.68.md`](../vi/nang-cap-0.67-len-0.68.md).

## Historical: `v0.67.0` (released 2026-12-26)

Architecture & performance fast path for zero-argument `.is_empty()` (`eval_call` helper `#[inline(never)] is_empty_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1158`, `ADR-098`, no API/ABI change, no `vis migrate`): returns `Bool` directly for `str`/`list`/`map`/`set`, skipping `builtin::method` dispatch and argument `Vec`; other types/arguments use the old path, matching VM; test covers empty values; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): isemptybench 61→45 ms (−26.23%), listbench47 106→107 ms (+0.94%, 1 ms), showbench46 359→361 ms (+0.56%, 2 ms — reported honestly), opt-bench 23→23 ms (0.00%), mapbench 19→19 ms (0.00%), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.66-len-0.67.md`](../vi/nang-cap-0.66-len-0.67.md).

## Historical: `v0.66.0` (released 2026-12-26)

Architecture & performance fast `.len()` for ASCII strings in the interpreter (`crates/vis-interp/src/interp/goi_ham.rs`, `VD-1156`, `ADR-097`, no API/ABI change, no `vis migrate`): the `Value::Str` arm of zero-argument `.len()` uses `is_ascii() ⇒ s.len()`, otherwise `chars().count()`, matching VM `try_fast_call_method`; test covers Unicode `héllo` and ASCII `abc`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): showbench46 365→359 ms (−1.64%), listbench47 110→111 ms (+0.91%, 1 ms), mapbench 19→19 ms (0.00%), opt-bench 24→23 ms (−4.17%, 1 ms outside scope reported honestly), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.65-len-0.66.md`](../vi/nang-cap-0.65-len-0.66.md).

## Historical: `v0.65.0` (released 2026-12-26)

Architecture & performance fast path for single-argument `map.get(k)`/`map.has(k)` (`eval_call` helper `#[inline(never)] map_get_has_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1154`, `ADR-096`, no API/ABI change, no `vis migrate`): for `Value::Map` receiver + `get`/`has` + exactly one argument with no named arguments, evaluates the key once and returns `Value::opt`/`Bool`; other shapes use `builtin::method`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): opt-bench 24→23 ms (−4.17%), listbench47 107→107 ms (0.00%), mapbench 19→19 ms (0.00%), showbench46 365→368 ms (+0.82%, 3 ms, reported honestly), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.64-len-0.65.md`](../vi/nang-cap-0.64-len-0.65.md).

## Historical: `v0.64.0` (released 2026-12-26)

Architecture & performance fast path for zero-argument `.len()` method calls (`eval_call`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1152`, `ADR-095`, no API/ABI change, no `vis migrate`): after receiver evaluation, returns `Int` directly for `str` (Unicode scalar count), `bytes`, `list`, `map`, `set`, skipping `builtin::method` dispatch and argument `Vec`; other types/arguments use the old path; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): showbench46 403→369 ms (−8.44%), listbench47 108→108 ms (0.00%), opt-bench 23→23 ms (0.00%), mapbench 19→19 ms (0.00%), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.63-len-0.64.md`](../vi/nang-cap-0.63-len-0.64.md).

## Historical: `v0.63.0` (released 2026-12-26)

Architecture & performance fast path for compound assignment `x += rhs` on a simple variable (`HStmt::Assign` with `AssignOp::Add` + `Var(id)`, `crates/vis-interp/src/interp/stmt.rs`, `VD-1150`, `ADR-094`, no API/ABI change, no `vis migrate`): preserves existence `t0566` → eval RHS → `checked_add` for ints (overflow/other types fall back to `builtin::bin`) → charge → `kiem_ghi_duoc` → slot write + `ghi_ngoai`; VM unchanged; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): showbench46 416→397 ms (−4.57%), mapbench 22→19 ms (−13.64%), opt-bench 23→23 ms (0.00%), listbench47 107→108 ms (+0.93%, 1 ms), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.62-len-0.63.md`](../vi/nang-cap-0.62-len-0.63.md).

## Historical: `v0.62.0` (released 2026-12-26)

Architecture & performance fast path for decimal integer literals (`parse_decimal_fast`, ASCII digits length 1..=18, u64 accumulation, fallback to `parse_int_lit` preserving errors) and no temporary `String` allocation for float literals without `_` (`crates/vis-runtime/src/lit.rs`, `VD-1148`, `ADR-093`, no API/ABI change, no `vis migrate`); shared by interpreter and VM; 0 `unsafe`, 0 new dependency. A/B release binary (21 interp pairs): opt-bench 24→23 ms (−4.17%), mapbench 24→22 ms (−8.33%), listbench47 108→107 ms (−0.93%), showbench46 429→427 ms (−0.47%), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.61-len-0.62.md`](../vi/nang-cap-0.61-len-0.62.md).

## Historical: `v0.61.0` (released 2026-12-26)

Architecture & performance direct env-slot write for `xs[i] = v` (`list[T]`/`map[K,V]`) in `HStmt::Assign` (`VD-1146`, `ADR-092`, no API/ABI change, no `vis migrate`): after index/RHS evaluation and charge, calls `gan_chi_so` directly on `env.get_mut(id)` once (no `cu` clone, no `tach_o`/`ghi_o`), preserving `kiem_ghi_duoc`/`ghi_ngoai` and CoW aliasing; VM unchanged. A/B release binary (21 interp pairs): listbench47 125→117 ms (−6.40%), showbench46 446→422 ms (−5.38%), opt-bench/mapbench 23→24 ms (+4.35%, 1 ms resolution). `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.60-len-0.61.md`](../vi/nang-cap-0.60-len-0.61.md).

## Historical: `v0.60.0` (released 2026-12-26)

Architecture & performance O(1) capacity estimate for `HExpr::Interp` via `String::with_capacity(parts.len()*8)` (`VD-1144`, `ADR-091`, no API/ABI change, no `vis migrate`): removes the per-evaluation `parts` scan while keeping one allocation; output/order/`show_into`/`ExprSpec`/traps unchanged; VM unchanged. A/B release binary (11 interp pairs): showbench46 472→428 ms (−9.32%), listbench47 116→117 ms (+0.86% layout noise), opt-bench/mapbench 0.00%. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.59-len-0.60.md`](../vi/nang-cap-0.59-len-0.60.md).

## Historical: `v0.59.0` (released 2026-12-26)

Architecture & performance int comparison (`Eq/Ne/Lt/Le/Gt/Ge` Bool directly) and non-negative `%` (`checked_rem`) fast paths in `HExpr::Bin` (`VD-1142`, `ADR-090`, no API/ABI change, no `vis migrate`); negative/zero falls back to `builtin::bin` preserving traps; VM unchanged. A/B release binary (11 interp pairs): listbench47 116→116 ms (0.00%), showbench46 461→460 ms (−0.22%), opt-bench 25→24 ms (−4.00%), mapbench 25→23 ms (−8.00%). `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.58-len-0.59.md`](../vi/nang-cap-0.58-len-0.59.md).

## Historical: `v0.58.0` (released 2026-12-26)



Architecture & performance preallocated `HExpr::Interp` string buffer via `String::with_capacity` (`VD-1140`, `ADR-089`, no API/ABI change, no `vis migrate`): estimates literal.len()+1 plus 6 bytes per interpolated node; output, evaluation order, `show_into`, `ExprSpec` and traps unchanged; VM unchanged. A/B release binary (11 interp pairs): listbench47 117→115 ms (−1.71%), showbench46 473→462 ms (−2.33%), opt-bench/mapbench 0.00%. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.57-len-0.58.md`](../vi/nang-cap-0.57-len-0.58.md).

## Historical: `v0.57.0` (released 2026-12-26)



`v0.57.0` is an **architecture & performance inline `worker_tick` guard + `worker_tick_cham`** release (`ST-1604`..`ST-1606`, `VD-1138`, `ADR-088`, no API/ABI change, no `vis migrate`): `Interp::worker_tick` `#[inline]` returns `None` when `steps & 1023 != 0`, only 1024-step boundary calls `worker_tick_cham` preserving runtime `worker_tick`; VM unchanged. A/B release binary (11 interp pairs): listbench47 130→128 ms (−1.54%), showbench46 501→477 ms (−4.79%), opt-bench 27→26 ms (−3.70%), mapbench 25→25 ms (0.00%). `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.56-len-0.57.md`](../vi/nang-cap-0.56-len-0.57.md).

## Historical: `v0.56.0` (released 2026-12-26)



`v0.56.0` is an **architecture & performance split `charge` into inline fast path + `charge_cham`** release (`ST-1601`..`ST-1603`, `VD-1136`, `ADR-087`, no API/ABI change, no `vis migrate`): inline `charge` returns `None` when budget off and no worker lease, otherwise calls `charge_cham`; VM unchanged. A/B release binary (11 interp pairs): listbench47 126→120 ms (−4.76%), showbench46 546→511 ms (−6.41%), opt-bench 31→29 ms (−6.45%), mapbench 27→25 ms (−7.41%). `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.55-len-0.56.md`](../vi/nang-cap-0.55-len-0.56.md).

## Historical: `v0.55.0` (released 2026-12-26)

`v0.55.0` is an **architecture & performance skip `charge` when budget is off** release (`ST-1598`..`ST-1600`, `VD-1134`, `ADR-086`, no API/ABI change, no `vis migrate`): `Interp` captures `budget_on` at construction and `charge` returns `None` immediately when disabled; VM unchanged. A/B release binary (11 interp pairs): `listbench47` 129→126 ms (−2.33%), `showbench46` 532→518 ms (−2.63%), `opt-bench`/`mapbench` 0.00%. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.54-len-0.55.md`](../vi/nang-cap-0.54-len-0.55.md).

## Historical: `v0.54.0` (released 2026-12-26)

`v0.54.0` is an **architecture & performance `x = x + rhs` fast path** release (`ST-1595`..`ST-1597`, `VD-1132`, `ADR-085`, no API/ABI change, no `vis migrate`): `HStmt::Assign` fast path for `x = x + rhs` preserves eval/charge order; VM unchanged. A/B release binary (11 interp pairs): `listbench47` 134→128 ms (−4.48%), `opt-bench` 29→28 ms (−3.45%), `showbench46`/`mapbench` 0.00%. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.53-len-0.54.md`](../vi/nang-cap-0.53-len-0.54.md).

## Historical: `v0.53.0` (released 2026-12-26)

`v0.53.0` is an **architecture & performance single var assignment fast path + inline value-ops** release (`ST-1592`..`ST-1594`, `VD-1130`, `ADR-084`, no API/ABI change, no `vis migrate`): `HStmt::Assign` fast path for `Var(id)` `Set` (not `Opt`, RHS not `Call`), `#[inline]` `gan_chi_so`/`doc_chi_so`/`dat`/`chi_so`; VM unchanged. A/B release binary (9 interp pairs): `listbench47` 141→133 ms (−5.67%), `opt-bench` 31→30 ms (−3.23%), `showbench46` −3.31% (high variance, not claimed), `mapbench` 0.00%. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.52-len-0.53.md`](../vi/nang-cap-0.52-len-0.53.md).

## Historical: `v0.52.0` (released 2026-12-26)

`v0.52.0` is an **architecture & performance `int op int` fast path** release (`ST-1589`..`ST-1591`, `VD-1128`, `ADR-083`, no API/ABI change, no `vis migrate`): the `_` branch of `HExpr::Bin` in `eval.rs` returns `Value::Int` directly for `(Int, Int)` with `Add`/`Sub`/`Mul` via `checked_*`; overflow/other falls back to `builtin::bin`; VM unchanged. A/B release binary (5 interp pairs): `listbench47` 150→139 ms (−7.33%), `opt-bench` 31→30 ms (−3.23%), `showbench46` −0.92% (not claimed), `mapbench` 0.00%. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.51-len-0.52.md`](../vi/nang-cap-0.51-len-0.52.md).

## Historical: `v0.51.0` (released 2026-12-26)

`v0.51.0` is an **architecture & performance `assign_depth` fast path** release (`ST-1586`..`ST-1588`, `VD-1126`, `ADR-082`, no API/ABI change, no `vis migrate`): for `xs[i] = v` with a `Var(id)` base, reads `dep = opt_depth_ty` directly when `sym_ty[id]` is `List(el)`/`Map(_, v)`, otherwise keeps `assign_depth`; VM unchanged. A/B release binary (5 interp pairs): `listbench47` 167→152 ms (−8.98%), `showbench46` −0.19% (noise), `opt-bench`/`mapbench` 0.00%. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.50-len-0.51.md`](../vi/nang-cap-0.50-len-0.51.md).

## Historical: `v0.50.0` (released 2026-12-26)

`v0.50.0` is an **architecture & performance FNV hashing for interpreter internal symbol tables** release (`ST-1583`..`ST-1585`, `VD-1124`, `ADR-081`, no API/ABI change, no `vis migrate`): `FnvMap`/`FnvSet` with `vis_core::value::Fnv`; `fns`/`lam_params`/`consts`/`const_dang`/`tags`/`sym_ty`/`fn_rets`/`mutable`/`enum_tags`/`rec_ghi` and frame `mutable` switched to FNV; VM unchanged. A/B release binary (5 interp pairs): `listbench47` 180→168 ms (−6.67%), `opt-bench` 32→31 ms (−3.12%), `mapbench` 28→27 ms (−3.57%), `showbench46` within noise. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.49-len-0.50.md`](../vi/nang-cap-0.49-len-0.50.md).

## Historical: `v0.49.0` (released 2026-12-26)

`v0.49.0` is an **architecture & performance interpreter hot path** release (`ST-1580`..`ST-1582`, `VD-1122`, `ADR-080`, no API/ABI change, no `vis migrate`): `vao_expr` calls `worker_tick` only when `steps & 1023 == 0`; `HExpr::Index` fast paths for in-bounds `List`/`Bytes`/`Map`, fallback to `index_of` for byte-exact traps. A/B release binary (5 interp pairs): `listbench47` 193→183 ms (−5.18%), `showbench46` 584→545 ms (−6.68%), `opt-bench` 35→32 ms (−8.57%). `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.48-len-0.49.md`](../vi/nang-cap-0.48-len-0.49.md).

## Historical: `v0.48.0` (released 2026-12-26)

`v0.48.0` is an **architecture & performance disabled-budget fast path** release (`ST-1577`..`ST-1579`, `VD-1120`, `ADR-079`, no API/ABI change, no `vis migrate`): `thread_local! BUDGET_ON: Cell<bool>` mirrored with `Budget.enabled`; `fee::charge` returns `None` without `borrow_mut` when budget is off; `#[inline]` on `fee::charge`/`Interp::charge`; enabled budget/quota/trace unchanged. A/B release binary (5 interp pairs, `--unlimited-budget`): `listbench47` 220→189 ms (−14.09%), `showbench46` 671→582 ms (−13.26%), `opt-bench` 39→34 ms (−12.82%); default budget no regression within noise. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.47-len-0.48.md`](../vi/nang-cap-0.47-len-0.48.md).

## Historical: `v0.47.0` (released 2026-12-26)

`v0.47.0` is an **architecture & performance FNV hashing for the interpreter `EnvMap`** release (`ST-1574`..`ST-1576`, `VD-1118`, `ADR-078`, no API/ABI change, no `vis migrate`): `EnvMap = HashMap<u32, Value, BuildHasherDefault<Fnv>>`, `Env = Rc<RefCell<EnvMap>>`, construction/GC/tests updated, VM unchanged. A/B release binary (5 interp pairs): `listbench47` 251→220 ms (−12.35%), `listbench_orig` 24→21 ms (−12.50%), `showbench46` 730→667 ms (−8.63%), `jsonfloatbench46` 231→225 ms (−2.60%), `opt-bench` 42→40 ms (−4.76%). `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.46-len-0.47.md`](../vi/nang-cap-0.46-len-0.47.md).

## Historical: `v0.46.0` (released 2026-12-26)

`v0.46.0` is an **architecture & performance Show/JSON formatting** release (`ST-1571`..`ST-1573`, `VD-1116`, `ADR-077`, no API/ABI change, no `vis migrate`): `Value::show_into` writes direct `show_*_into` primitives for char/float/size/duration/percent/bytes; `json::float_json_into`/`Enc::so_float` write directly into the buffer; VM `fast_interp` uses `show_char_into`/`show_into`; Show/JSON byte-identical. A/B release binary (5 pairs): `showbench` 500,000-loop VM 527→420 ms (−20.30%), interp 811→726 ms (−10.48%); `jsonfloatbench` 200,000-loop VM 173→147 ms (−15.03%), interp 270→232 ms (−14.07%). `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.45-len-0.46.md`](../vi/nang-cap-0.45-len-0.46.md).

## Historical: `v0.45.0` (released 2026-12-26)

`v0.45.0` is an **architecture & performance interpolation** release (`ST-1568`..`ST-1570`, `VD-1114`, `ADR-076`, no API/ABI change, no `vis migrate`): `Value::show_into` is exposed; interpreter frame/sync interpolation appends directly into the buffer (`push_str`/`show_into`) instead of `format!("{out}{piece}")`/temporary `v.show()`; Show byte-identical, VM `fast_interp` unchanged. A/B on release binary (2,000,000-loop `"k{i}"`, `taskset -c 2`, `--interp --time --no-cache --unlimited-budget`, 5 pairs): median interp 567 → 530 ms (−6.53%), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.44-len-0.45.md`](../vi/nang-cap-0.44-len-0.45.md).

## Historical: `v0.44.0` (released 2026-12-26)

`v0.44.0` is an **architecture & performance** release (`ST-1565`..`ST-1567`, `VD-1112`, `ADR-075`, no API/ABI change, no `vis migrate`): refactor of the `stream` pull hot path (`stream_pull.rs`) — `pull_ops(host, src, ops, span)` uses `split_last_mut` to drop `enum Buoc` and per-element callback/`Rc` clones in `Map`/`Filter`/`FilterMap`/`TakeWhile`/`DropWhile`/`FlatMap`, preserving lazy semantics/`ST-1409`/traps/reentry. A/B on release binary (`streambench` 2000 loops, `taskset -c 2`, 5 interleaved pairs): VM 847 → 819 ms (−3.31%), interp 1894 → 1840 ms (−2.85%), stdout matches. `API-STD = 665/35` unchanged. See [`../vi/nang-cap-0.43-len-0.44.md`](../vi/nang-cap-0.43-len-0.44.md).

## Historical: `v0.43.0` (released 2026-12-26)

`v0.43.0` is an **additive** release (`ST-1562`..`ST-1564`, `VD-1110`, `ADR-074`, no `vis migrate`): 2 chunk operations on `bytes` — `chunks_exact(data, size) -> list[bytes]` (`size <= 0` traps VS0501 naming the function; empty ⇒ `[]`; `size > len` ⇒ `[]`; `floor(len/size)` consecutive chunks of exact length `size`, trailing remainder dropped, like Rust `slice::chunks_exact`), `rchunks(data, size) -> list[bytes]` (`size <= 0` traps VS0501; empty ⇒ `[]`; `size >= len` ⇒ `[data]`; splits right→left, leftmost chunk may be shorter, like Rust `slice::rchunks`); `MAX_LIST_ELEMS` trap; byte units, binary-safe, no new cap ⇒ `API-STD = 665/35` (`665 = 273 Result + 70 Option + 322 non-channel`). See [`../vi/nang-cap-0.42-len-0.43.md`](../vi/nang-cap-0.42-len-0.43.md).

## Historical: `v0.42.0` (released 2026-12-26)

`v0.42.0` is an **additive** release (`ST-1559`..`ST-1561`, `VD-1108`, `ADR-073`, no `vis migrate`): 2 fixed-size chunk / sliding window operations on `bytes` — `chunks(data, size) -> list[bytes]` (`size <= 0` traps VS0501 naming the function; empty data ⇒ `[]`; `size >= len` ⇒ `[data]`; consecutive chunks of length `size`, final chunk may be shorter, like Rust `slice::chunks`), `windows(data, size) -> list[bytes]` (`size <= 0` traps VS0501; `size > len` ⇒ `[]`; overlapping windows sliding left→right, like Rust `slice::windows`); `MAX_LIST_ELEMS` trap; byte units, binary-safe, no new cap ⇒ `API-STD = 663/35` (`663 = 273 Result + 70 Option + 320 non-channel`). See [`../vi/nang-cap-0.41-len-0.42.md`](../vi/nang-cap-0.41-len-0.42.md).

## Historical: `v0.41.0` (released 2026-12-26)

`v0.41.0` is an **additive** release (`ST-1556`..`ST-1558`, `VD-1106`, `ADR-072`, no `vis migrate`): 4 prefix/suffix operations on `bytes` — `remove_prefix`/`remove_suffix` (never error: match ⇒ remainder, no match/empty ⇒ original data), `strip_prefix`/`strip_suffix` (`bytes?`: `Some(remainder)`/`None`, empty ⇒ `Some(data)`); byte units, binary-safe, no new cap ⇒ `API-STD = 661/35` (`661 = 273 Result + 70 Option + 318 non-channel`). See [`../vi/nang-cap-0.40-len-0.41.md`](../vi/nang-cap-0.40-len-0.41.md).

## Historical: `v0.40.0` (released 2026-12-26)

`v0.40.0` is an **additive** release (`ST-1553`..`ST-1555`, `VD-1104`, `ADR-071`, no `vis migrate`): `bytes.is_empty(data)` (empty ⇒ true), `bytes.repeat(data, n)` (repeat bytes; `n < 0` traps VS0501; empty data ⇒ `b""` for any `n >= 0`; total > `MAX_BYTES` 10^7 traps; same convention as `str.repeat`), `bytes.reverse(data)` (reverse byte order, binary-safe); non-channel, no new cap ⇒ `API-STD = 657/35`. See [`../vi/nang-cap-0.39-len-0.40.md`](../vi/nang-cap-0.39-len-0.40.md).

## Historical: `v0.39.0` (released 2026-12-25)

`v0.39.0` is an **additive** release (`ST-1550`..`ST-1552`, `VD-1102`, `ADR-070`, no `vis migrate`): adds 6 ASCII classification predicates to `bytes` — `is_ascii_hexdigit`, `is_ascii_lowercase`, `is_ascii_uppercase`, `is_ascii_control`, `is_ascii_graphic`, `is_ascii_punctuation` (non-empty, every byte in the group; Rust `u8::is_ascii_*`; binary-safe, non-channel, no new cap ⇒ `API-STD = 654/35`). See [`../vi/nang-cap-0.38-len-0.39.md`](../vi/nang-cap-0.38-len-0.39.md).

## Historical: `v0.38.0` (released 2026-12-25)

`v0.38.0` is an **additive** release (`ST-1547`..`ST-1549`, `VD-1100`, `ADR-069`, no `vis migrate`): `bytes.is_ascii` (true iff every byte < 0x80; empty ⇒ true), `bytes.is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace` (non-empty and every byte in the group; Rust `u8::is_ascii_*` table, whitespace excludes VT 0x0B; same convention as `str.is_ascii*`); binary-safe, non-channel, no new cap ⇒ `API-STD = 648/35` (`648 = 273 Result + 68 Option + 307 non-channel`). See [`../vi/nang-cap-0.37-len-0.38.md`](../vi/nang-cap-0.37-len-0.38.md).

## Historical: `v0.37.0` (released 2026-12-25)

`v0.37.0` is an **additive** release (`ST-1544`..`ST-1546`, `VD-1098`, `ADR-068`, no `vis migrate`): `bytes.split_terminator(data, sep) -> list[bytes]` splits left-to-right on non-overlapping matches and drops the trailing empty part when `data` ends with `sep` (Rust `str::split_terminator` byte table; empty `sep` yields `["", bytes...]`, empty data ⇒ `[""]`); `MAX_LIST_ELEMS` cap traps; binary-safe, non-channel, no new cap ⇒ `API-STD = 643/35` (`643 = 273 Result + 68 Option + 302 non-channel`). See [`../vi/nang-cap-0.36-len-0.37.md`](../vi/nang-cap-0.36-len-0.37.md).

## Historical: `v0.36.0` (released 2026-12-25)

`v0.36.0` is an **additive** release (`ST-1541`..`ST-1543`, `VD-1096`, `ADR-067`, no `vis migrate`): `bytes.split_inclusive(data, sep) -> list[bytes]` splits left-to-right on non-overlapping matches and keeps `sep` at the end of each part (except the final remainder), like Rust `str::split_inclusive` on bytes (`sep` empty: `b"abc"` ⇒ `[b"", b"a", b"b", b"c"]`, `b""` ⇒ `[b""]`; `b"a,b,"`/`b","` ⇒ `[b"a,", b"b,"]`; empty `data` with non-empty `sep` ⇒ `[]`; `MAX_LIST_ELEMS` cap traps); binary-safe including `0x00`/`0x80..=0xFF`, non-channel, no new cap ⇒ `API-STD = 642/35` (`642 = 273 Result + 68 Option + 301 non-channel`). See [`../vi/nang-cap-0.35-len-0.36.md`](../vi/nang-cap-0.35-len-0.36.md).

## Historical: `v0.35.0` (released 2026-12-25)

`v0.35.0` is an **additive** release (`ST-1538`..`ST-1540`, `VD-1094`, `ADR-066`, no `vis migrate`): `bytes.rsplitn(data, sep, n) -> list[bytes]` splits right-to-left into at most `n` parts returned right-to-left (Rust `str::rsplitn` byte table; empty `sep` follows the Rust table, max `len(data)+2` parts; `n < 0` ⇒ `VS0501` trap naming the function; `n=0` ⇒ `[]`; `n=1` ⇒ `[data]`; `MAX_LIST_ELEMS` cap traps); binary-safe including `0x00`/`0x80..=0xFF`, non-channel, no new cap ⇒ `API-STD = 641/35` (`641 = 273 Result + 68 Option + 300 non-channel`). See [`../vi/nang-cap-0.34-len-0.35.md`](../vi/nang-cap-0.34-len-0.35.md).

## Historical: `v0.34.0` (released 2026-12-25)

`v0.34.0` is an **additive** release (`ST-1535`..`ST-1537`, `VD-1092`, `ADR-065`, no `vis migrate`): `bytes.count_ignore_ascii_case(data, needle) -> int` counts non-overlapping left-to-right occurrences under `eq_ignore_ascii_case` (fold ASCII `A-Z`/`a-z`; other bytes must match exactly including `0x00`/`0x80..=0xFF`; empty `needle` ⇒ `data.len() + 1`, `b""` ⇒ `1`; no match/longer ⇒ `0`); non-allocating, non-channel, no new cap, binary-safe ⇒ `API-STD = 640/35` (`640 = 273 Result + 68 Option + 299 non-channel`). See [`../vi/nang-cap-0.33-len-0.34.md`](../vi/nang-cap-0.33-len-0.34.md).

## Historical: `v0.33.0` (released 2026-12-25)

`v0.33.0` is an **additive** release (`ST-1532`..`ST-1534`, `VD-1090`, `ADR-064`, no `vis migrate`): `bytes.find_ignore_ascii_case(data, needle) -> int?` returns the first ASCII case-insensitive byte offset (`needle` empty ⇒ `Some(0)`, longer/no match ⇒ `None`) and `bytes.contains_ignore_ascii_case(data, needle) -> bool` checks for any match (`needle` empty ⇒ `true`); non-allocating, binary-safe including `0x00`/`0x80..=0xFF`, no new cap ⇒ `API-STD = 639/35` (`639 = 273 Result + 68 Option + 298 non-channel`). See [`../vi/nang-cap-0.32-len-0.33.md`](../vi/nang-cap-0.32-len-0.33.md).

## Historical: `v0.32.0` (released 2026-12-25)

`v0.32.0` is an **additive** release (`ST-1529`..`ST-1531`, `VD-1088`, `ADR-063`, no `vis migrate`): `bytes.starts_with_ignore_ascii_case(data, prefix) -> bool` and `bytes.ends_with_ignore_ascii_case(data, suffix) -> bool` check starts/ends with ASCII case folding (`A-Z`/`a-z`; other bytes must match exactly including `0x00`/`0x80..=0xFF`; empty prefix/suffix ⇒ `true`); linear, no allocation, non-channel, no new cap ⇒ `API-STD = 637/35` (`637 = 273 Result + 67 Option + 297 non-channel`). See [`../vi/nang-cap-0.31-len-0.32.md`](../vi/nang-cap-0.31-len-0.32.md).

## Historical: `v0.31.0` (released 2026-12-25)

`v0.31.0` is an **additive** release (`ST-1526`..`ST-1528`, `VD-1086`, `ADR-062`, no `vis migrate`): `bytes.eq_ignore_ascii_case(a, b) -> bool` compares ASCII case-insensitively (same length, A-Z/a-z folded, other bytes exact including `0x00`/`0x80..=0xFF`), `bytes.to_ascii_lowercase(data) -> bytes` (`A-Z`→`a-z`), `bytes.to_ascii_uppercase(data) -> bytes` (`a-z`→`A-Z`); only ASCII letters change, linear, non-channel, no new cap ⇒ `API-STD = 635/35` (`635 = 273 Result + 67 Option + 295 non-channel`). See [`../vi/nang-cap-0.30-len-0.31.md`](../vi/nang-cap-0.30-len-0.31.md).

## Historical: `v0.30.0` (released 2026-12-25)

`v0.30.0` is an **additive** release (`ST-1523`..`ST-1525`, `VD-1084`, `ADR-061`, no `vis migrate`): `bytes.splitn(data, sep, n) -> list[bytes]` splits into at most `n` parts (last part keeps the remainder including unused separators; `sep` empty follows Rust `str::splitn` byte table; `n=0` ⇒ `[]`, `n=1` ⇒ `[data]`) and `bytes.replace_n(data, old, new, n) -> bytes` replaces at most `n` first non-overlapping matches left-to-right (`old` empty follows Rust `replacen` byte table; `n=0` ⇒ copy); `n < 0` ⇒ `VS0501` trap naming the function; binary-safe, caps `MAX_LIST_ELEMS`/`MAX_BYTES` ⇒ `API-STD = 632/35` (`632 = 273 Result + 67 Option + 292 non-channel`). See [`../vi/nang-cap-0.29-len-0.30.md`](../vi/nang-cap-0.29-len-0.30.md).

## Historical: `v0.29.0` (released 2026-12-25)

`v0.29.0` is an **additive** release (`ST-1520`..`ST-1522`, `VD-1082`, `ADR-060`, no `vis migrate`): `bytes.trim_ascii(bytes) -> bytes`, `bytes.trim_ascii_start` and `bytes.trim_ascii_end` strip ASCII whitespace at both ends/start/end using Rust `u8::is_ascii_whitespace` = {space, TAB, LF, FF, CR} (not VT 0x0B, NUL, 0x85, 0xA0 or bytes ≥ 0x80); linear, binary-safe, non-channel, no new resource cap ⇒ `API-STD = 630/35` (`630 = 273 Result + 67 Option + 290 non-channel`). See [`../vi/nang-cap-0.28-len-0.29.md`](../vi/nang-cap-0.28-len-0.29.md).

## Historical: `v0.28.0` (released 2026-12-25)

`v0.28.0` is an **additive** release (`ST-1517`..`ST-1519`, `VD-1080`, `ADR-059`, no `vis migrate`): `bytes.trim_start_matches`/`bytes.trim_end_matches(bytes, bytes) -> bytes` strip repeated occurrences of `pattern` at the start/end (`pattern` empty ⇒ original `data`; not matching or longer than `data` ⇒ original; all repeated matches ⇒ `b""`); `bytes.trim_matches(bytes, bytes) -> bytes` strips the start first then the end of the remainder without crossing (`b"aaa"`/`b"aa"` ⇒ `b"a"`, `b"ababa"`/`b"aba"` ⇒ `b"ba"`); all linear, binary-safe including `0x00`/`0xFF`, no new resource cap ⇒ `API-STD = 627/35` (`627 = 273 Result + 67 Option + 287 non-channel`). See [`../vi/nang-cap-0.27-len-0.28.md`](../vi/nang-cap-0.27-len-0.28.md).

## Historical: `v0.27.0` (released 2026-12-25)

`v0.27.0` is an **additive** release (`ST-1514`..`ST-1516`, `VD-1078`, `ADR-058`, no `vis migrate`): `bytes.last_index_of(bytes, bytes) -> int?` returns the last byte offset of `needle` (empty needle ⇒ `Some(data.len())`; overlap allowed `b"aaaa"`/`b"aa"` ⇒ `Some(2)`; no match or longer needle ⇒ `None`), `bytes.contains(bytes, bytes) -> bool` tests subslice containment (empty needle ⇒ `true`), `bytes.count(bytes, bytes) -> int` counts non-overlapping left-to-right occurrences (empty needle ⇒ `data.len() + 1`, `b""`/`b""` ⇒ `1`); all three are allocation-free, linear, binary-safe including `0x00`/`0xFF` ⇒ `API-STD = 624/35` (`624 = 273 Result + 67 Option + 284 non-channel`). See [`../vi/nang-cap-0.26-len-0.27.md`](../vi/nang-cap-0.26-len-0.27.md).

## Historical: `v0.26.0` (released 2026-12-25)

`v0.26.0` is an **additive** release (`ST-1511`..`ST-1513`, `VD-1076`, `ADR-057`, no `vis migrate`): `bytes.trim(bytes, bytes) -> bytes` strips every byte at both ends of `data` that appears in the `cutset` byte set (empty cutset ⇒ original `data`; all bytes in cutset ⇒ `b""`; binary-safe including `0x00`/`0xFF`); `bytes.trim_start`/`bytes.trim_end` strip only at the start/end; all three are non-channel, linear time via a 256-entry table, no new resource cap ⇒ `API-STD = 621/35` (`621 = 273 Result + 66 Option + 282 non-channel`). See [`../vi/nang-cap-0.25-len-0.26.md`](../vi/nang-cap-0.25-len-0.26.md).

## Historical: `v0.25.0` (released 2026-12-25)

`v0.25.0` is an **additive** release (`ST-1508`..`ST-1510`, `VD-1074`, `ADR-056`, no `vis migrate`): `bytes.rsplit(bytes, bytes) -> list[bytes]` splits right-to-left returning parts in reverse order (Rust `rsplit` semantics including empty separator; resource trap beyond `MAX_LIST_ELEMS`); `bytes.replace_first`/`bytes.replace_last(bytes, bytes, bytes) -> bytes` replace the first/last non-overlapping occurrence (empty old ⇒ insert at start/append at end; resource trap beyond `MAX_BYTES`) ⇒ `API-STD = 618/35` (`618 = 273 Result + 66 Option + 279 non-channel`). See [`../vi/nang-cap-0.24-len-0.25.md`](../vi/nang-cap-0.24-len-0.25.md).

## Historical: `v0.24.0` (released 2026-12-25)

## Historical: `v0.24.0` (released 2026-12-25)

`v0.24.0` is an **additive** release (`ST-1505`..`ST-1507`, `VD-1072`, `ADR-055`, no `vis migrate`): `bytes.join(list[bytes], bytes) -> bytes` joins parts with a separator (empty list ⇒ `b""`, one part ⇒ copy, beyond `MAX_BYTES` ⇒ resource trap like `concat`); `bytes.split_once(bytes, bytes) -> list[bytes]?` and `bytes.rsplit_once(bytes, bytes) -> list[bytes]?` split at the first/last non-overlapping occurrence into `Some([prefix, suffix])` or `None` (empty separator follows Rust `split_once`/`rsplit_once`) ⇒ `API-STD = 615/35` (`615 = 273 Result + 66 Option + 276 non-channel`). See [`../vi/nang-cap-0.23-len-0.24.md`](../vi/nang-cap-0.23-len-0.24.md).

## Historical: `v0.23.0` (released 2026-12-25)

## Historical: `v0.23.0` (released 2026-12-25)

`v0.23.0` is an **additive** release (`ST-1502`..`ST-1504`, `VD-1070`, `ADR-054`, no `vis migrate`): `bytes.split(bytes, bytes) -> list[bytes]` and `bytes.replace(bytes, bytes, bytes) -> bytes` add binary splitting/replacing directly on `bytes` (non-overlapping left-to-right, empty segments kept; empty separator splits into single bytes; empty old inserts new at every byte boundary; `MAX_LIST_ELEMS`/`MAX_BYTES` resource caps trap like `concat`) ⇒ `API-STD = 612/35` (`612 = 273 Result + 64 Option + 275 non-channel`). See [`../vi/nang-cap-0.22-len-0.23.md`](../vi/nang-cap-0.22-len-0.23.md).

## Historical: `v0.22.0` (released 2026-12-25)

`v0.22.0` is an **additive** release (`ST-1499`..`ST-1501`, `VD-1068`, `ADR-053`, no `vis migrate`): `base64.encode_url_str(str) -> str` and `base64.decode_url_str(str) -> Result[str, Error]` add URL-safe RFC 4648 §5 (no padding) directly for strings (UTF-8 bytes); decoding follows `decode_url` rules/errors then strict UTF-8 (`Err(Error)` data on invalid UTF-8) ⇒ `API-STD = 610/35` (`610 = 273 Result + 64 Option + 273 non-channel`). See [`../vi/nang-cap-0.21-len-0.22.md`](../vi/nang-cap-0.21-len-0.22.md).

## Historical: `v0.21.0` (released 2026-12-25)

`v0.21.0` is an **additive** release (`ST-1496`..`ST-1498`, `VD-1066`, `ADR-052`, no `vis migrate`): `compress.gzip_encode_level(bytes, int) -> Result[bytes, Error]`, `compress.zlib_encode_level(bytes, int) -> Result[bytes, Error]` and `compress.deflate_encode_level(bytes, int) -> Result[bytes, Error]` add selectable compression `level` in `0..=9` (`0` stored, `9` max; level `6` matches `*_encode` defaults); out-of-range levels return data `Err(Error)` `"mức nén phải trong 0..=9"` without panicking ⇒ `API-STD = 608/35` (`608 = 272 Result + 64 Option + 272 non-channel`). See [`../vi/nang-cap-0.20-len-0.21.md`](../vi/nang-cap-0.20-len-0.21.md).

## Historical: `v0.20.0` (released 2026-12-25)

`v0.20.0` is an **additive** release (`ST-1493`..`ST-1495`, `VD-1064`, `ADR-051`, no `vis migrate`): `compress.deflate_encode(bytes) -> Result[bytes, Error]` and `compress.deflate_decode(bytes) -> Result[bytes, Error]` add raw DEFLATE (RFC 1951; no zlib/gzip header, no checksum), using `flate2` `DeflateEncoder`/`DeflateDecoder` (`Compression::default`), with the 64 MiB decompression cap (`COMPRESS_MAX_OUTPUT_BYTES`); corrupt data or exceeding the cap returns `Err(Error)` without panicking, and formats are not auto-detected across gzip/zlib/deflate ⇒ `API-STD = 605/35` (`605 = 269 Result + 64 Option + 272 non-channel`). See [`../vi/nang-cap-0.19-len-0.20.md`](../vi/nang-cap-0.19-len-0.20.md).

## Historical: `v0.19.0` (released 2026-12-25)

`v0.19.0` is an **additive** release (`ST-1489`..`ST-1492`, `VD-1062`, `ADR-050`, no `vis migrate`): `base64.encode_url_bytes(bytes) -> str` and `base64.decode_url_bytes(str) -> Result[bytes, Error]` (RFC 4648 §5 URL-safe alphabet, no padding; same errors as `decode_url`) ⇒ `API-STD = 603/35` (`603 = 267 Result + 64 Option + 272 non-channel`); encode optimizations use direct `Vec<u8>`/`from_utf8` chunks (base64 encode A/B ~−35% interp/~−39% VM; hex encode+decode ~−20%/~−9%) with byte-identical output and error positions. See [`../vi/nang-cap-0.18-len-0.19.md`](../vi/nang-cap-0.18-len-0.19.md).

## Historical: `v0.18.0` (released 2026-12-25)

`v0.18.0` is an **additive** release (`ST-1485`..`ST-1488`, `VD-1060`, `ADR-049`, no `vis migrate`): `http.get_resp_bytes`/`http.get_resp_bytes_timeout` — binary GET returning `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` for every HTTP status (no redirect, gzip 2xx, cookie jar, H1/H2 sync + async reactor, fail-closed cap) ⇒ `API-STD = 601/35` (`601 = 266 Result + 64 Option + 271 non-channel`). `base64` decoding now uses a 256-byte lookup table (same padding/trailing-bit errors; A/B benchmark 16 KB × 1000: interpreter 89→21 ms, VM 85→20 ms, about −76%). See [`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md).

## Historical: `v0.17.0` (released 2026-12-25)

`v0.17.0` is an **additive** release (`ST-1482`..`ST-1484`, `VD-1058`, no `vis migrate`): `http.request_bytes`/`http.request_bytes_timeout` accept a binary `bytes` body (8 MiB cap) and return `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` for every HTTP status (no redirect; H1/H2 sync + async reactor `DayDuBytes`, fail-closed cap); `API-STD = 599/35` (`599 = 264 Result + 64 Option + 271 non-channel`). Non-goals: `request_bytes` redirect/streaming body, binary multipart parts, `get_bytes*` GET-only, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, std named/default args, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control; soak 24h not run. See [`../vi/nang-cap-0.16-len-0.17.md`](../vi/nang-cap-0.16-len-0.17.md).

## Historical: `v0.16.0` (released 2026-12-25)

Historical `v0.16.0` is an **additive** release (`ST-1449`..`ST-1479`, `VD-1056`, no `vis migrate`): `http.get_bytes`/`http.get_bytes_timeout` binary GET (raw bytes, redirects ≤5, cookie jar, gzip, 8 MiB cap; sync + async reactor); `http.parse_multipart` UTF-8 text parser (RFC 2046 boundary, `filename*` RFC 5987, obs-fold, header CTL rejection); performance work on `stream.fold` VM, `json.get_path*`, `toml.decode` and `toml.encode`; two INI roundtrip fixes; `vis lint --fix` L003 single-line removal; `vis-state-check` freeze-constant checks. Non-goals: binary multipart parts, `get_bytes*` status/headers, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, std named/default args, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control; soak 24h not run. See [`../vi/nang-cap-0.15-len-0.16.md`](../vi/nang-cap-0.15-len-0.16.md).


## New in `v0.14.0` (released 2026-12-19)

`v0.14.0` is an **additive** release (`ST-1393`, `VD-1010`/`VD-1011`) focused on first-class time types, IANA/DST timezones and TOML local date-time. No existing API was removed or changed (`API-STD` grows from 502 to **565 functions across 34 modules**; `565 = 248 Result + 64 Option + 253 non-channel`; `API-CODES` remains 59).

- **Seven first-class built-in types** (`Value::Time(Rc<TimeValue>)`, `Value` stays 32 B): `Instant` (UTC epoch milliseconds), `DateTime` (instant + fixed offset ±23:59), `TimeZone` (`Utc` / fixed offset / IANA name), `ZonedDateTime` (instant + `TimeZone` + current offset), `PlainDate`, `PlainTime`, `PlainDateTime` (civil date/time without timezone). Millisecond precision, proleptic Gregorian years `0000..=9999`, `==`/`!=`, `cmp`/`hash`, `show`/`str` (canonical formats), `SendValue::Time` for workers; wrong type assignment is rejected statically with `VS0412`. `PlainDateTime.epoch_ms()`/`from_ms()` treat civil time as if UTC; `DateTime` does not retain the `-00:00` sign.
- **63 new `std/time` functions** (22 → 85): `Instant` 6 (`instant_now`/`from_ms`/`ms`/`add_ms`/`diff_ms`/`format_utc`), `DateTime` 10 (`datetime_now`/`from_ms`/`parse`/`format`/`instant`/`ms`/`offset`/`plain`/`add_ms`/`weekday`), `TimeZone` 6 (`zone`/`zone_utc`/`zone_fixed`/`zone_name`/`zone_is_fixed`/`zone_offset_at`), `ZonedDateTime` 13 (`in_zone`/`zoned_from_ms`/`zoned_from_plain`/`zoned_instant`/`zoned_ms`/`zoned_zone`/`zoned_offset`/`zoned_format`/`zoned_plain`/`zoned_datetime`/`zoned_with_zone`/`zoned_add_ms`/`zoned_start_of_day`), `PlainDate` 9, `PlainTime` 8, `PlainDateTime` 11. Short method aliases via `time_method_alias` (`d.format()`, `i.epoch_ms()`, `zdt.format()`, `pd.add_days(1)`, `p.in_zone(z, "reject")`, …) match between type checker and runtime; full `time.*` calls remain available.
- **Explicit DST gap/fold policy**: `zoned_from_plain(pdt, zone, policy)` (and `pdt.in_zone(zone, policy)`) takes `reject|earlier|later|compatible`. For a **gap** (spring-forward nonexistent local time): `reject` ⇒ `Err`, `earlier` = earliest instant, `later`/`compatible` = latest instant. For a **fold** (fall-back repeated local time): `reject` ⇒ `Err`, `earlier`/`compatible` = earliest instant, `later` = latest instant. `zoned_start_of_day` uses `compatible`.
- **IANA tzdb provider**: prefers `/usr/share/zoneinfo`, overridden by `VIS_TZDIR` then `TZDIR` (absolute paths), TZif v1–v4 validation, per-thread cache 32. On native targets, an **embedded fallback of 33 common IANA zones** is used when the system provider fails/is missing (Windows/minimal hosts). WASM does not bundle the table (keeps the 1.90 MiB gzip budget, warning above 1.80 MiB; `ST-1403` is 1,335,798 B): use UTC, fixed offsets or `VIS_TZDIR`; missing tzdb ⇒ `Err`.
- **TOML local date/time/local date-time**: `std/toml` decodes/encodes local date-time (`1979-05-27T07:32:00`, space normalized to `T`), local date (`1979-05-27`) and local time (`07:32:00`) as canonical strings in `Json.Str`, preserving up to 9 fractional digits; valid date/time strings encode unquoted.

**Honest limits of `v0.14.0`**: not the full Temporal API (7 types only, milliseconds, years `0000..=9999`, Gregorian only, no custom format strings for the new types); `PlainDateTime.epoch_ms()`/`from_ms()` are civil-time-as-UTC; `DateTime` does not keep `-00:00`; TZif parser remains a subset (basic POSIX-TZ footer); embedded fallback covers 33 zones on native only; WASM without tzdb returns `Err`; `sleep_ms` stays synchronous. Wider hardening/concurrency/HTTP/plugin-runtime items in `KE-HOACH-0.14.0.md` are **not** part of this release; soak 24h/fuzz 8h were not run on this release; no `1.0.0` tag. See [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md).

- **Historical additions through `v0.15.0`/`v0.16.0` (`ST-1418`, 0.15-2B)**: `std/sync` adds 14 functions — `AtomicInt`/`AtomicBool` (`new/load/store/add/sub/swap/cas`, `Ordering::SeqCst`; `store` returns previous value) and closure-scoped `Mutex`/`RwLock`/`Once`/`WaitGroup`/`Semaphore` (`mutex_new`/`mutex_with`, `rwlock_new`/`rwlock_read`/`rwlock_write`, `once_new`/`once_with`, `waitgroup_new`/`waitgroup_add`/`waitgroup_done`/`waitgroup_wait`, `semaphore_new`/`semaphore_available`/`semaphore_with`; RAII unlock on trap, non-poisoning, same-thread reentry returns `Err`, callback `Pending` traps; `once_with` error resets for retry; semaphore permit RAII with finite timeout; `ST-1429` adds keyed BLAKE3 `crypto.blake3_keyed`/`blake3_keyed_bytes` with 32-byte key). `v0.16.0`: **597 functions / 35 modules** (`597 = 262 Result + 64 Option + 271 non-channel`); `ST-1433` adds `http.sse(stream[str]) -> HttpResp` (chunked `text/event-stream`, lazy per-event writes, `HEAD` does not pull); `ST-1449` adds `http.parse_multipart(content_type, body) -> Result[list[map[str, str]], Error]` (RFC 2046 boundary + `Content-Disposition` form-data, text parts only, limits 64 KiB headers/part, 100 headers/part, 1024 parts, 64 params/header, 8 MiB body; `ST-1461` adds `filename*` RFC 5987 UTF-8 taking precedence over `filename` and obs-fold unfolding, binary parts still unsupported); `ST-1452` adds `http.get_bytes`/`http.get_bytes_timeout` returning raw `bytes` (2xx only, redirects ≤5, gzip, 8 MiB cap; also works on async frames via the shared reactor state machine). `ST-1482` adds `http.request_bytes`/`http.request_bytes_timeout` (binary request body, `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` for every HTTP status, no redirect, H1/H2 sync + async reactor) ⇒ **599 functions / 35 modules** (`599 = 264 Result + 64 Option + 271 non-channel`). Limits: no `Mutex[T]`/`try_with`.

## Historical: new in `v0.13.0` (released 2026-12-19)

- **`std/text`** (4 functions): `text.normalize(s, form)` performs full Unicode normalization (NFC/NFD/NFKC/NFKD; an invalid form returns `Err(Error)`), `text.casefold(s)` is a pragmatic **approximation** of full Unicode CaseFolding (Unicode lowercase plus `ß`/`ẞ` → `ss` and `ς` → `σ`; it does not merge ligatures such as `ﬁ`/`ﬀ` or rare compatibility classes), `text.graphemes(s)` is an **approximate** UAX #29 segmenter (combining marks, variation selectors, emoji modifiers/tags, ZWJ, regional-indicator flag pairs, CRLF; known limits include Hangul jamo, Indic conjunct reordering, exotic keycaps and GB9c, which may split into more clusters than standard UAX #29), and `text.word_count(s)` counts Unicode whitespace-separated words without a morphological dictionary or word-break rules.
- **`std/compress`** (9 functions): `compress.gzip_encode`/`gzip_decode` (RFC 1952; decoding uses `MultiGzDecoder` so concatenated gzip members are accepted), `compress.zlib_encode`/`zlib_decode` (RFC 1950), `compress.deflate_encode`/`deflate_decode` (raw DEFLATE RFC 1951, since `v0.20.0`), and, since `v0.21.0`, `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` (level `0..=9`, out of range ⇒ `Err(Error)`) operate on `bytes`. Decompression output is capped at **64 MiB** (`COMPRESS_MAX_OUTPUT_BYTES`) to prevent zip bombs; corrupt data or exceeding the cap returns `Err(Error)` rather than panicking.
- **`std/coll`** (5 functions): `coll.sorted_insert(xs, item)`, `coll.sorted_remove(xs, item)`, and `coll.merge_sorted(a, b)` return `Result[list[T], Error]` (an unsorted list, `NaN`, incomparable values, or list-size cap ⇒ `Err(Error)`; `merge_sorted` is stable and takes equal elements from `a` first); `coll.rotate_left(xs, n)`/`coll.rotate_right(xs, n)` return `list[T]` (modulo rotation, negative `n` reverses direction, empty ⇒ `[]`, never panics).
- **`std/testing`** (6 functions): `testing.assert_eq`, `assert_ne`, `assert_true`, `assert_false`, `assert_ok`, `assert_err` return `Result[(), Error]` (`Ok(())` on success, data `Err(Error)` on failure — never panic/trap; messages format values compactly with depth/length caps).
- **`std/shell`** (6 pure functions, never runs a shell): `shell.quote_posix`, `quote_windows`, `join_posix`, `join_windows`, `split_posix`, `split_windows` all return `Result[..., Error]`; NUL ⇒ `Err`. POSIX quoting uses the safe set `[A-Za-z0-9_@%+=:,./-]`; Windows quoting follows `CommandLineToArgvW`/MSVCRT (not `cmd.exe` escaping); `split_posix` does no expansion/command substitution and no line-continuation/glob/`~`; `split_windows` splits only on space/tab.
- **Historical `v0.13.0` additions to existing modules**: `std/time` adds `parse_rfc3339`, `format_rfc3339`, `format_rfc3339_offset`, `add_ms`, `start_of_day`, `now_rfc3339` (mandatory offset `Z`/`±HH:MM` up to ±23:59, fractional seconds truncated to ms, years `0000..=9999`) and IANA/DST `zone_offset`/`format_rfc3339_zone` (below); `std/net` adds `udp_bind`, `udp_local_addr`, `udp_send_to`, `udp_recv_from`, `udp_close`, `resolve` (UDP handles `U<n>`, `max_bytes` 1..=65507, `timeout_ms = 0` blocks, non-UTF-8 ⇒ `Err`; `cap[Net]` applies to bind/send/resolve); `std/crypto` adds `blake3(str) -> str` and `blake3_bytes(list[int]) -> Result[str, Error]` (32-byte hex, pure Rust; no keyed/derive/XOF/SIMD yet); `std/toml` decodes/encodes RFC 3339 offset date-time as a normalized string (local date/time/date-time not yet supported).

- **`std/time` IANA timezone/DST** (2 functions, `ST-1385`): `time.zone_offset(ms, tz) -> Result[int, Error]` returns the offset in **minutes** at UTC instant `ms` (`Asia/Tokyo` 540, `America/New_York` -300 in winter / -240 in summer, `UTC`/`utc` = 0); `time.format_rfc3339_zone(ms, tz) -> Result[str, Error]` prints `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM` (UTC prints `+00:00`, never `Z`, handles date/leap changes and rejects years outside `0000..=9999`). Provider reads TZif v1–v4 from `/usr/share/zoneinfo`, overridden by `VIS_TZDIR` then `TZDIR` (must be absolute), prefers 64-bit blocks, rejects traversal/symlinks/files >1 MiB, caches up to 32 entries per thread; missing tzdb/Windows/WASI ⇒ `Err`, `UTC`/`utc` always works; `--interp`≡VM. Basic POSIX-TZ footer only (unsupported footers fall back to the last transition/type 0; pre-first-transition uses type 0; odd LMT seconds truncate to minutes). At the time of `v0.13.0` there were no first-class `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime` types yet and `std/toml` local date/time was unsupported; these were added in `v0.14.0` (historical note).
- **Lazy `stream[T]` adapters** (`ST-1386`, `ST-1415`, total **22** methods): lazy `flat_map(fn(T) -> list[U] | stream[U])` (nested streams flattened lazily, `ST-1423`), `take_while(fn(T) -> bool)`, `drop_while(fn(T) -> bool)`, `enumerate()` (pair `tuple[int, T]` like `list.enumerate`), `chain(stream|list)`, `zip(stream|list)`; consumers `fold(init, fn(acc, x))`, `any(fn)`, `all(fn)`, `find(fn) -> T?`, `last() -> T?`, `nth(int) -> T?`, `try_collect() -> Result[list[T], E]`, `try_for_each(fn(T) -> ()) -> Result[(), E]` (on `stream[Result[T,E]]`, short-circuiting at `Err` without pulling further). Tyck checks callbacks/arity/types (`VS0412`/`VS0401`), interp≡VM, GC handles new ops, `Value` stays 32 B. Limits: no `Iterator[T]` trait/`Iterable`/`.lazy()`/`for await`; `try_*` catches element `Err` only (source errors still trap); since `ST-1409`, `zip` estimates remaining length for List/Set/Range pipelines and pulls the shorter side first, avoiding extra pulls from the longer side when estimable (otherwise one extra element may still be pulled).
- **Derives `Default`/`Ord`/`Hash`** (`ST-1388`): concrete and generic `type`/`enum` accept `derives Default, Ord, Hash`; `T.default()`/`T.default[int]()` builds a default (primitives 0/false/""/…, empty containers, `None`, `Result` prefers `Ok(default T)`, records all fields, enum picks the first constructible variant; no `#[default]`; nested generic field instantiation not deeply analysed); `Ord` generates `cmp(self, other) -> int` (-1/0/1 lexicographic by field/variant declaration order, nested list/set/map/Option/Result/record/enum); `Hash` generates `hash(self) -> int` FNV-1a 64-bit returning a non-negative 63-bit int, sets/maps order-independent; universal `x.cmp(y)`/`x.hash()` and bounds `[T: Ord]`/`[T: Hash]`; user `impl` wins. `float`/`fn`/unsupported types are rejected `VS0403` for `Ord`/`Hash` (`t0628`/`t0629`), `Default` uses `t0630`/`t0631` (`t0627` is `cap[Env] @`, not a derive message); unknown derives still rejected.
- **Profiler subset** (`ST-1390`): `vis run --profile <file>` / `--profile=<file>` writes a one-line JSON report (`schema_version`, `engine`, `steps`, `elapsed_us`, `exit_code`, `stdout_bytes`, `stderr_bytes`, `functions[{name,calls}]` sorted by byte name; lambdas `<lambda>`, module/`$async` prefixes stripped); not allowed with `--dry`/`--dump-bytecode`/`--dump-deps`; errors before runtime write nothing; no effect on program stdout/stderr/exit; since `ST-1398`: aggregates worker calls (`--workers > 1`) and async entries (`async fn main`); debugger DAP/coverage lcov not included.
- **Historical: capability enforcement and plugin ABI in `v0.13.0`**: `cap[Env]` and `cap[Term]` are enforced under strict caps (`--strict-caps` default, or whenever the program declares any cap): `env.get`/`has`/`get_or`/`require` require a matching `cap[Env]` (`@ "NAME"` allowlist or bare/`@ "*"` for all variables), `env.vars` returns only allowed entries, `std/term.*` and `io.is_tty`/`io.read_line`/`io.read_stdin` require `cap[Term]`; missing capability traps `VS0604` naming only the variable. `env.parse`, `io.eprint`/`eprintln`, `print`/stdout, and `std/log` do not require `cap[Term]`. Plugin ABI is now `VIS_PLUGIN_ABI_V3 = 3` (compatible with V1/V2; manifest v3 `timeout_ms`/`memory_max`/`fuel`; `fuel` is parsed but not runtime-enforced yet, `memory_max` is static-only, bytes streaming is not implemented, and WASI still grants only `cap[Dir]`).

Modules are grouped under the `std/...` namespace: arguments, collections, strings,
numbers, time, IO, filesystem, network, processes, SQLite, JSON/TOML,
regex, crypto helpers, and more. Functions that can fail return
`Result[T, Error]`. Since `ST-1417`, the built-in `Error` record also carries machine-readable
`kind: str` and `code: str` fields (defaults `"error"` and `""`; the old 3-field syntax still works),
and `Result.context` preserves the source error's `kind`/`code`.

## Intrinsic methods

`Option` and `Result` share a 23-method core — `map`, `and_then`,
`unwrap_or`, `ok_or`, `context`, … — so absence and failure compose without
`null` or exceptions. Lists, strings, maps, sets, streams, and bytes carry
their own intrinsic methods:

```vis
let xs = [1, 2, 3, 4]
print(xs.map(x => x * x).filter(x => x > 5).sum())
print("  hello  ".trim().upper())
```

```vis
let name: str? = Some("An")
print(name.unwrap_or("friend"))
```

## Reading input

```vis
use std/io

io.eprint("Your name? ")
let name = match io.read_line():
    Ok(s): s.trim()
    Err(e): "friend"
print("Hello, {name}!")
```

On the web, type the input into the playground's input box instead; each
line answers one `io.read_line()` call.
