<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 표준 라이브러리 개요

[Tiếng Việt](../README.md) · [English](../en/stdlib-overview.md) · [日本語](../ja/stdlib-overview.md) · [简体中文](../zh/stdlib-overview.md) · **한국어**

`main`(`v0.90.0`, 2026-12-26: **35개 모듈 665개 함수**; 역사 `v0.55.0`은 665개 함수/35개 모듈, `v0.52.0`은 665개 함수/35개 모듈, `v0.49.0`은 665개 함수/35개 모듈, `v0.48.0`은 665개 함수/35개 모듈, `v0.47.0`은 665개 함수/35개 모듈, `v0.46.0`은 665개 함수/35개 모듈, `v0.45.0`은 665개 함수/35개 모듈, `v0.44.0`은 665개 함수/35개 모듈, `v0.43.0`은 665개 함수/35개 모듈, `v0.42.0`은 663개 함수/35개 모듈, `v0.41.0`은 661개 함수/35개 모듈, `v0.40.0`은 657개 함수/35개 모듈, `v0.39.0`은 654개 함수/35개 모듈, `v0.38.0`은 648개 함수/35개 모듈, `v0.37.0`은 643개 함수/35개 모듈, `v0.36.0`은 642개 함수/35개 모듈, `v0.35.0`은 641개 함수/35개 모듈, `v0.34.0`은 640개 함수/35개 모듈, `v0.33.0`은 639개 함수/35개 모듈, `v0.32.0`은 637개 함수/35개 모듈, `v0.31.0`은 635개 함수/35개 모듈, `v0.30.0`은 632개 함수/35개 모듈, `v0.29.0`은 630개 함수/35개 모듈, `v0.28.0`은 627개 함수/35개 모듈, `v0.27.0`은 624개 함수/35개 모듈, `v0.26.0`은 621개 함수/35개 모듈, `v0.25.0`은 618개 함수/35개 모듈, `v0.24.0`은 615개 함수/35개 모듈, `v0.23.0`은 612개 함수/35개 모듈, `v0.22.0`은 610개 함수/35개 모듈, `v0.21.0`은 608개 함수/35개 모듈, `v0.20.0`은 605개 함수/35개 모듈, `v0.19.0`은 603개 함수/35개 모듈, `v0.18.0`은 601개 함수/35개 모듈, `v0.17.0`은 599개 함수/35개 모듈, `v0.16.0`은 597개 함수/35개 모듈, `v0.15.0`은 594/35, `v0.14.0`은 565/34, `v0.13.0`은 502/34, `v0.12.0`은 461/29): 현재 표면은 **35개 모듈 665개 함수**(`665 = 273 Result + 70 Option + 322 비채널`)입니다. 이전 버전 `v0.7.0`은 공개 API를 457개 함수/29개 모듈로 동결했고 `v0.8.0`은 `proc.spawn_with`, `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes`를 추가하고 `path.is_abs`를 제거했습니다(`path.is_absolute` 사용). 전체 시그니처 목록은 저장소의 `agent/API-STD.txt`에 생성되며, 웹 [참조 페이지](https://viscript.vifast.org/ko/guide/reference)에서 필터와 함께 확인할 수 있습니다.
이전 버전 `v0.7.0`은 공개 API를 457개 함수/29개 모듈로 동결했고 `v0.8.0`은 `proc.spawn_with`, `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes`를 추가하고 `path.is_abs`를 제거했습니다(`path.is_absolute` 사용). 전체 시그니처 목록은 저장소의 `agent/API-STD.txt`에 생성되며, 웹 [참조 페이지](https://viscript.vifast.org/ko/guide/reference)에서 필터와 함께 확인할 수 있습니다.

## `main` 미릴리스(`ST-1703` 이후 · `v0.90.0` 지향)

`bytes` 빠른 경로 확장(`bytes_contains_nhanh`에 `eq_ignore_ascii_case`/`strip_prefix`/`strip_suffix`/`remove_prefix`/`remove_suffix`, `coll_nhanh`에 `to_ascii_lowercase`/`to_ascii_uppercase`; `VD-1204`, `ADR-121`). 테스트 `st1703_bytes_affix_nhanh`, `vis-interp --lib` 36/36, 릴리스 바이너리 A/B interp 21쌍(`taskset -c 3`): bytesaffix 293→148 ms (−49.49%, 145 ms), strreplace −3.57% (2 ms), collops +4.55% (3 ms), strmisc +2.11% (2 ms), strsplit −1.68% (3 ms), strlookup +1.35% (3 ms), listmap +1.17% (2 ms), bytesidx +0.89% (1 ms), bytesops 0.00%, strparse −1.32% (2 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts 0.00%, strends −1.82% (1 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 −1.11% (4 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +2.99% (2 ms), opt-bench −4.17% (1 ms), mapbench 0.00%, stdout 일치. `API-STD = 665/35` 불변, `vis migrate` 없음.

## 역사: `v0.89.0`(2026-12-26 릴리스)

2인수 `str.replace`/`replace_first`/`replace_last` 빠른 경로를 `str_thay_nhanh`(`goi_ham_str.rs`, `eval_call`에서 호출; `from`/`to` 1회 평가, `replace` 비중복, 빈 `from` Rust 기준, `kiem_ket_thay`와 같은 `STR_MAX_BYTES` 검사 및 `builtin::method` 폴백; `VD-1202`, `ADR-120`)에 추가. 테스트 `st1700_str_replace_nhanh`, `vis-interp --lib` 35/35, 릴리스 바이너리 A/B interp 21쌍(`taskset -c 3`): strreplace 123→56 ms (−54.47%, 67 ms), collops −2.94% (2 ms), strmisc −1.04% (1 ms), strsplit +1.13% (2 ms), strlookup −0.89% (2 ms), listmap −1.14% (2 ms), bytesidx 0.00%, bytesops −1.35% (1 ms), strparse +2.01% (3 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims +2.22% (1 ms), strpreds/strascii 0.00%, strstarts −1.82% (1 ms), strends/strcontains 0.00%, listbench47 +0.93% (1 ms), showbench46 +0.82% (3 ms layout), pushbench −1.27% (1 ms), setaddbench −2.50% (1 ms), mapinsbench −4.29% (3 ms), opt-bench/mapbench 0.00%, stdout 일치. `API-STD = 665/35` 불변, `vis migrate` 없음.

## 역사: `v0.88.0`(2026-12-26 릴리스)

인수 없는 `map.keys`/`map.values`, `list.reverse`(CoW), `bytes.hex`/`bytes.list`/`bytes.reverse` 빠른 경로를 helper `coll_nhanh`(`goi_ham_coll.rs`, `eval_call`에서 호출; `VD-1200`, `ADR-119`)에 추가. 테스트 `st1697_coll_nhanh`, `vis-interp --lib` 34/34, 릴리스 바이너리 A/B interp 21쌍(`taskset -c 3`): collops 137→68 ms (−50.36%, 69 ms), strmisc +1.04% (1 ms), strsplit −1.13% (2 ms), strlookup +1.36% (3 ms), listmap −1.70% (3 ms), bytesidx +2.80% (3 ms), bytesops +1.37% (1 ms), strparse +1.38% (2 ms), strmeta +2.33% (1 ms), strupplow +1.92% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii 0.00%, strstarts −1.82% (1 ms), strends −1.79% (1 ms), strcontains −3.09% (3 ms), listbench47 −0.93% (1 ms), showbench46 −2.20% (8 ms layout), pushbench +3.95% (3 ms), setaddbench +2.56% (1 ms), mapinsbench +2.99% (2 ms), opt-bench/mapbench 0.00%, stdout 일치. `API-STD = 665/35` 불변, `vis migrate` 없음.

## 역사: `v0.87.0`(2026-12-26 릴리스)

`str` 빠른 경로를 `goi_ham_str.rs`에 통합하고 `split`(빈 sep은 VS 기준 scalar 분리), `trim_matches`/`trim_start_matches`/`trim_end_matches`(scalar 집합), `lines`, `split_whitespace` 추가(`VD-1198`, `ADR-118`). 테스트 `st1694_str_split_trim_matches_nhanh`, `vis-interp --lib` 33/33, 릴리스 바이너리 A/B interp 21쌍(`taskset -c 3`): strmisc 204→97 ms (−52.45%, 107 ms), strsplit +2.91% (5 ms), strlookup +2.14% (5 ms), listmap +2.38% (4 ms), bytesidx +0.94% (1 ms), bytesops −1.35% (1 ms), strparse +2.10% (3 ms), strmeta −2.22% (1 ms), strupplow/strtrims/strpreds/strascii/strstarts/strends 0.00%, strcontains +1.09% (1 ms), listbench47 0.00%, showbench46 −1.11% (4 ms layout), pushbench +1.23% (1 ms), setaddbench/mapinsbench/mapbench 0.00%, opt-bench −4.17% (1 ms), stdout 일치. `API-STD = 665/35` 불변, `vis migrate` 없음.

## 역사: `v0.86.0`(2026-12-26 릴리스)

단일 인수 `str` 빠른 경로(`remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches`)를 `str_nhanh`(`goi_ham_str.rs`, `eval_call`에서 호출, 인수 1회 평가, 불일치 remove는 원래 문자열, split once는 정확히 2부분, 비중복 matches와 Rust 호환 빈 needle; `VD-1196`, `ADR-117`)로 확장. 테스트 `st1691_str_split_nhanh`, `vis-interp --lib` 32/32, 릴리스 바이너리 A/B interp 21쌍(`taskset -c 3`): strsplit 281→174 ms (−38.08%, 107 ms), strlookup 0.00%, listmap −1.75% (3 ms), bytesidx −0.93% (1 ms), bytesops +1.37% (1 ms), strparse −2.05% (3 ms), strmeta −2.33% (1 ms), strupplow/strtrims/strpreds 0.00%, strascii +2.17% (1 ms), strstarts 0.00%, strends +5.26% (3 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 +0.57% (2 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +1.54% (1 ms), opt-bench/mapbench 0.00%, stdout 일치. `API-STD = 665/35` 불변, `vis migrate` 없음.

## 역사: `v0.85.0`(2026-12-26 릴리스)

단일 인수 `str` 빠른 경로(`contains`/`starts_with`/`ends_with`/`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix`)를 `str_nhanh`(`goi_ham_str.rs`, `eval_call`에서 호출, 인수 1회 평가, Unicode scalar find/rfind, Rust 호환 빈 needle, strip Option; `VD-1194`, `ADR-116`)로 확장. 테스트 `st1688_str_find_nhanh`, `vis-interp --lib` 31/31, 릴리스 바이너리 A/B interp 21쌍(`taskset -c 3`): strlookup 330→216 ms (−34.55%, 114 ms), listmap −1.62% (3 ms), bytesidx −0.86% (1 ms), bytesops 0.00%, strparse 0.00%, strmeta −4.17% (2 ms), strupplow −1.96% (1 ms), strtrims −2.22% (1 ms), strpreds/strascii 0.00%, strstarts +1.85% (1 ms), strends 0.00%, strcontains +1.10% (1 ms), listbench47 −0.93% (1 ms), showbench46 −1.67% (6 ms layout), pushbench/setaddbench 0.00%, mapinsbench −1.49% (1 ms), opt-bench −3.85% (1 ms), mapbench 0.00%, stdout 일치. `API-STD = 665/35` 불변, `vis migrate` 없음.

## 역사: `v0.84.0`(2026-12-26 릴리스)

단일 인수 `list.contains`/`index_of`/`last_index_of`(`goi_ham_list.rs`의 `list_tim_nhanh`), `map.contains_key`(`map_get_has_nhanh` 확장), `bytes.get(i)`(`goi_ham_bytes.rs`의 `bytes_get_nhanh`)를 interpreter `eval_call`에서 고속화(인수 1회 평가, 구조적 `eq`, 음수/범위 밖 ⇒ None; `VD-1192`, `ADR-115`). 테스트 `st1685_list_map_lookup_nhanh`, `vis-interp --lib` 30/30, 릴리스 바이너리 A/B interp 21쌍(`taskset -c 3`): listmap 276→173 ms (−37.32%, 103 ms), bytesidx −0.93% (1 ms), bytesops 0.00%, strparse −0.68% (1 ms), strmeta 0.00%, strupplow +2.00% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts/strends/strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 +1.63% (6 ms layout), pushbench −1.32% (1 ms), setaddbench/mapinsbench/opt-bench/mapbench 0.00%, stdout 일치. `API-STD = 665/35` 불변, `vis migrate` 없음.

## 역사: `v0.83.0`(2026-12-26 릴리스)

단일 인수 `bytes` 4개 메서드(`index_of`, `count`, `find_ignore_ascii_case`, `count_ignore_ascii_case`)를 helper `bytes_contains_nhanh`에 추가(helper `bytes_contains_nhanh`, 본체 `goi_ham_bytes.rs`, `eval_call`에서 호출, `VD-1190`, `ADR-114`, API/ABI 변경 없음, `vis migrate` 없음): 인수 1회 평가, 빈 needle `contains` true, case 변형은 `eq_ignore_ascii_case`; R5c `format!` 2회 + `Vec` args + 디스패치 제거; 테스트 `st1682_bytes_idx_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): bytesidx 187→108 ms (−42.25%, 79 ms), bytesops +1.35% (1 ms), strparse +1.35% (1 ms), strmeta/strupplow/strtrims/strpreds/strascii/strstarts/strends/push/setadd/mapins 0.00%, strcontains +1.10% (1 ms), list +0.94% (1 ms), show +1.39% (5 ms layout), opt +4.17% (1 ms), map −5.00% (1 ms), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.82-bidx-0.83.md`](../vi/nang-cap-0.82-bidx-0.83.md).

## 역사: `v0.82.0`(2026-12-26 릴리스)

단일 인수 `bytes` 조건자 6종(`starts_with`, `ends_with`, `contains`, `starts_with_ignore_ascii_case`, `ends_with_ignore_ascii_case`, `contains_ignore_ascii_case`) 빠른 경로(helper `bytes_contains_nhanh`, 본체 `goi_ham_bytes.rs`, `eval_call`에서 호출, `VD-1188`, `ADR-113`, API/ABI 변경 없음, `vis migrate` 없음): 인수 1회 평가, 빈 needle `contains` true, case 변형은 `eq_ignore_ascii_case`; R5c `format!` 2회 + `Vec` args + 디스패치 제거; 테스트 `st1679_bytes_pred_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): bytesops 194→75 ms (−61.34%, 119 ms), strparse +0.68% (1 ms), strmeta +2.27% (1 ms), strupplow +1.92% (1 ms), strtrims −2.13% (1 ms), strpreds/strascii/strstarts/strcontains/push/setadd/map 0.00%, strends +5.36% (3 ms), list −0.93% (1 ms), show +1.08% (4 ms layout), mapins +1.43% (1 ms), opt +4.00% (1 ms), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.81-bytes-0.82.md`](../vi/nang-cap-0.81-bytes-0.82.md).

## 역사: `v0.81.0`(2026-12-26 릴리스)

무인수 `str.parse_int`/`str.parse_float`/`str.parse_bool` 빠른 경로(`eval_call` helper `str_parse_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1186`, `ADR-112`, API/ABI 변경 없음, `vis migrate` 없음): `Option` từ `parse::<i64>()`, `f64` hữu hạn và bool `true`/`false`; R5c `format!` 2회 + `Vec` args + 디스패치 제거; 테스트 `st1676_str_parse_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): strparse 220→154 ms (−30.00%, 66 ms), strmeta −2.33% (1 ms), strupplow +2.00% (1 ms), strtrims/strpreds/strstarts/list/setadd/opt/map 0.00%, strascii +2.22% (1 ms), strends −1.79% (1 ms), strcontains +4.21% (4 ms bimodal; rerun 0.00%), show +1.65% (6 ms layout), push −1.30% (1 ms), mapins −2.94% (2 ms), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.80-parse-0.81.md`](../vi/nang-cap-0.80-parse-0.81.md).

## 역사: `v0.80.0`(2026-12-26 릴리스)

무인수 `str.byte_len`/`str.char_count`/`str.reverse` 빠른 경로(`eval_call` helper `str_meta_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1184`, `ADR-111`, API/ABI 변경 없음, `vis migrate` 없음): `s.len()`/`s.chars().count()`/`s.chars().rev().collect()`; R5c `format!` 2회 + `Vec` args + 디스패치 제거; 테스트 `st1673_str_meta_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): strmeta 130→43 ms (−66.92%, 87 ms), strupplow +2.00% (1 ms), strtrims +2.08% (1 ms), strpreds −2.13% (1 ms), strascii/strstarts/strends/strcontains 0.00%, list −1.80% (2 ms), show −1.57% (6 ms layout), push 0.00%, setadd −2.44% (1 ms), mapins −1.39% (1 ms), opt/map 0.00%, stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.79-meta-0.80.md`](../vi/nang-cap-0.79-meta-0.80.md).

## 역사: `v0.79.0`(2026-12-26 릴리스)

무인수 `str.upper`/`str.lower` 빠른 경로(`eval_call` helper `str_case_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1182`, `ADR-110`, API/ABI 변경 없음, `vis migrate` 없음): Unicode `to_uppercase`/`to_lowercase`; `STR_MAX_BYTES` 초과 시 `builtin::method`로 되돌아 trap 유지; R5c `format!` 2회 + `Vec` args + 디스패치 제거; 테스트 `st1670_str_case_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): strupplow 56→50 ms (−10.71%, 6 ms), strtrims −2.13% (1 ms), strpreds/strascii/strends/list/push/setadd/map 0.00%, strstarts +1.85% (1 ms), strcontains −1.05% (1 ms), show −1.64% (6 ms layout), mapins +3.03% (2 ms), opt +4.35% (1 ms), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.78-upper-0.79.md`](../vi/nang-cap-0.78-upper-0.79.md).

## 역사: `v0.78.0`(2026-12-26 릴리스)

무인수 `str.trim`/`trim_start`/`trim_end` 빠른 경로(`eval_call` helper `str_trim_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1180`, `ADR-109`, API/ABI 변경 없음, `vis migrate` 없음): Rust `str::trim*`(Unicode); 1바이트도 자르지 않으면(`t.len() == s.len()`) `String` 할당 없이 `recv` 반환; R5c `format!` 2회 + `Vec` args + 디스패치 제거; 테스트 `st1667_str_trim_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): strtrims 107→50 ms (−53.27%; rerun 99→47 ms −52.53%), strpreds +2.27% (1 ms), strascii 0.00%, strstarts/strends +1.85% (1 ms), strcontains +1.05% (1 ms), list −1.80% (2 ms), show +1.08% (4 ms layout), push/setadd/opt/map 0.00%, mapins +1.49% (1 ms), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.77-trim-0.78.md`](../vi/nang-cap-0.77-trim-0.78.md).

## 역사: `v0.77.0`(2026-12-26 릴리스)

무인수 `str` 조건자 7종(`is_ascii`, `is_ascii_digit`, `is_ascii_alphabetic`, `is_ascii_alphanumeric`, `is_ascii_whitespace`, `is_alphabetic`, `is_blank`) 빠른 경로(`eval_call` 공통 helper `str_pred_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1178`, `ADR-108`, API/ABI 변경 없음, `vis migrate` 없음): R5c `format!` 2회 + `Vec` args + 디스패치 제거; stdlib 계약 유지(빈 문자열: `is_ascii`/`is_blank` true, `is_ascii_*` 4종 false, `is_alphabetic` Unicode); 테스트 `st1664_str_pred_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): strpreds 121→43 ms (−64.46%), strascii/strstarts/strends 0.00%, strcontains bimodal first 94→99 (+5.32%, rerun 91→92 +1.10%, rerun3 91→91 0.00%), list 107→107 0.00%, show 363→367 (+1.10%, 4 ms layout, rerun +0.55%), push 76→75 (−1.32%, 1 ms), setadd 38→38 0.00%, mapins 68→67 (−1.47%, 1 ms), opt/map 0.00%, stdout 일치; strcontains 재실행 +1.10%(1 ms)/0.00%, show 재실행 +0.55%(2 ms). `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.76-pred-0.77.md`](../vi/nang-cap-0.76-pred-0.77.md).

## 역사: `v0.76.0`(2026-12-26 릴리스)

무인수 `str.is_ascii()` 빠른 경로(`eval_call` 분기, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1176`, `ADR-107`, API/ABI 변경 없음, `vis migrate` 없음): `Str` receiver·`name == "is_ascii"`·인수 없음·named 없음이면 `Bool(s.is_ascii())` 반환; R5c `format!` 2회 + `Vec` args + 디스패치 제거; 테스트 `st1661_str_is_ascii_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): strascii 97→45 ms (−53,61%), strstarts/strends 0,00%, strcontains 92→91 (−1,09%, 1 ms), list 110→111 (+0,91%, 1 ms), show 363→368 (+1,38%, 5 ms layout), push 0,00%, setadd 38→37 (−2,63%, 1 ms), mapins/opt/map 0,00%, stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.75-isascii-0.76.md`](../vi/nang-cap-0.75-isascii-0.76.md).

## 역사: `v0.75.0`(2026-12-26 릴리스)

단일 인수 `str.starts_with`/`str.ends_with` 빠른 경로(`eval_call` helper `#[inline(never)] str_contains_nhanh`에 `name` 추가, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1174`, `ADR-106`, API/ABI 변경 없음, `vis migrate` 없음): 인수 한 번 평가 후 `Bool` 반환, 타입 불일치는 `builtin::method` 폴백으로 trap 유지; R5c `format!` 2회 + `Vec` args 제거; 테스트 `st1658_str_starts_ends_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): {AB}, stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.74-prefix-0.75.md`](../vi/nang-cap-0.74-prefix-0.75.md).

## 역사: `v0.74.0`(2026-12-26 릴리스)

단일 인수 `str.contains(sub)` 빠른 경로(`eval_call` helper `#[inline(never)] str_contains_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1172`, `ADR-105`, API/ABI 변경 없음, `vis migrate` 없음): `Str` receiver·`name == "contains"`·위치 인수 1개·named 없음이면 인수를 한 번 평가해 `Bool(s.contains(sub))` 반환; 타입 불일치는 `builtin::method` 폴백으로 trap 유지; 테스트 `st1655_str_contains_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): strcontains 107→92 ms(−14.02%), strupper 59→60 ms(+1.69%, 1 ms), listbench47 0.00%, showbench46 재실행 0.00%(첫 회 +6.41% 레이아웃/바이모달 — 정직하게 보고), push/setadd/setrm/mapbench 0.00%, mapinsbench −10.47% 레이아웃, opt-bench +3.70%(1 ms 노이즈), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.73-contains-0.74.md`](../vi/nang-cap-0.73-contains-0.74.md).

## 역사: `v0.73.0`(2026-12-26 릴리스)

`StdId::from_name`을 통한 `sig_of(std/*)` O(1) 조회(`crates/vis-hir/src/stdlib/api.rs`, `VD-1170`, `ADR-104`, API/ABI 변경 없음, `vis migrate` 없음): 665개 `FUNCS.iter().find` 선형 탐색을 `StdId::from_name(name).map(|id| &FUNCS[id.index()])`로 대체; 결과 동일, VM 불변; 테스트 `st1652_sig_of_tra_nhanh`; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): mapinsbench 132→65 ms(−50.76%), maprmbench 162→79 ms(−51.23%), setaddbench 42→38 ms(−9.52%, 4 ms), setrmbench 50→43 ms(−14.00%, 7 ms), listbench47 108→107 ms(−0.93%, 1 ms), showbench46 365→359 ms(−1.64%, 6 ms), pushbench 76→76 ms(0.00%), opt-bench 23→23 ms(0.00%), mapbench 19→19 ms(0.00%), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.72-std-lookup-0.73.md`](../vi/nang-cap-0.72-std-lookup-0.73.md).

## 역사: `v0.72.0`(2026-12-26 릴리스)

단일 인수 `set.add(v)`/`set.remove(v)` 빠른 경로(`eval_call` helper `#[inline(never)] set_add_remove_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1168`, `ADR-103`, API/ABI 변경 없음, `vis migrate` 없음): `Set` receiver·위치 인수 1개·named 없음·`add|remove`이면 인수를 한 번 평가하고 `gan`이 대상 var와 일치하면 `tach_o`, 이어 `Rc::make_mut(&mut rc).insert(arg)` / `.remove(&arg)`; 그 외 `builtin::method` 폴백; 테스트 `st1649_set_add_remove_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): setaddbench 41→37 ms(−9.76%), setrmbench 47→39 ms(−17.02%), pushbench 76→76 ms(0.00%), listbench47 111→110 ms(−0.90%, 1 ms), showbench46 357→362 ms(+1.40%, 5 ms 레이아웃 — 정직하게 보고), opt-bench 23→23 ms(0.00%), mapbench 19→19 ms(0.00%), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.71-set-add-0.72.md`](../vi/nang-cap-0.71-set-add-0.72.md).

## 역사: `v0.71.0`(2026-12-26 릴리스)

단일 인수 `list.push(v)` 빠른 경로(`eval_call` helper `#[inline(never)] list_push_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1166`, `ADR-102`, API/ABI 변경 없음, `vis migrate` 없음): `List` receiver·`name == "push"`·`push_depth == 0`·위치 인수 1개·named 없음이면 인수를 한 번 평가해 `Rc::make_mut(rc).push(arg)`로 직접 갱신(올바른 CoW), 독립 `var` 쓰기 되돌림 유지 후 `Value::List` 반환; 그 외 `builtin::method` 폴백; 테스트 `st1646_list_push_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): pushbench 94→77 ms(−18.09%), listbench47 108→106 ms(−1.85%, 2 ms), showbench46 361→358 ms(−0.83%, 3 ms), opt-bench 24→24 ms(0.00%), mapbench 19→19 ms(0.00%), callbench 315→326 ms(+3.49%, 11 ms 레이아웃/바이모달 — 정직하게 보고, 재실행 +0.33%), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.70-push-0.71.md`](../vi/nang-cap-0.70-push-0.71.md).

## 역사: `v0.70.0`(2026-12-26 릴리스)

이름 있는 함수 호출 `call_hfn_than`의 임시 `Vec` 풀(`Interp` 끝의 `truoc_pool: Vec<Vec<u32>>`, `old_pool: Vec<Vec<(u32, Option<Value>)>>`, `crates/vis-interp/src/interp.rs` + `goi_ham.rs`, `VD-1164`, `ADR-101`, API/ABI 변경 없음, `vis migrate` 없음): `old`/`truoc`를 재사용하고 매 호출 SipHash `HashSet`를 같은 키 집합을 유지하는 재사용 가능한 선형 `Vec<u32>`로 대체; 중첩 호출은 다른 풀 버퍼 사용; 테스트 `st1643_pool_goi_ham_don_bien_cuc_bo`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): callbench 402→307 ms(−23.63%), listbench47 108→108 ms(0.00%), showbench46 356→361 ms(+1.40%, 5 ms 레이아웃 — 정직하게 보고), opt-bench 23→23 ms(0.00%), mapbench 19→19 ms(0.00%), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.69-pool-0.70.md`](../vi/nang-cap-0.69-pool-0.70.md).

## 역사: `v0.69.0`(2026-12-26 릴리스)

단일 인수 `set.union/intersect/diff` 빠른 경로 + `set` helper 공통화(`eval_call` helper `#[inline(never)] set_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1162`, `ADR-100`, API/ABI 변경 없음, `vis migrate` 없음): `Set` receiver + 인수 1개·named 없음에서 `has`는 `Bool`, 3 연산은 `union_voi`/`loc_giu`로 새 `Set` 반환, 그 외 `builtin::method` 폴백 — VM과 동일; 테스트 `st1640_set_ops_nhanh`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): setopsbench 34→32 ms(−5.88%), listbench47 116→115 ms(−0.86%, 1 ms), showbench46 355→358 ms(+0.85%, 3 ms — 정직하게 보고), opt-bench 24→23 ms(−4.17%, 1 ms 노이즈), mapbench 19→19 ms(0.00%), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.68-set-0.69.md`](../vi/nang-cap-0.68-set-0.69.md).

## 역사: `v0.68.0`(2026-12-26 릴리스)

단일 인수 `set.has(k)` 빠른 경로(`eval_call` helper `#[inline(never)] set_has_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1160`, `ADR-099`, API/ABI 변경 없음, `vis migrate` 없음): `Set`에서 키를 1회 평가해 `Bool` 반환, `builtin::method` 디스패치와 인수 `Vec` 제거; 다른 타입/인수 있음은 이전 경로 — VM과 동일; 테스트는 빈 값 검증; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): sethasbench 51→49 ms(−3.92%), listbench47 110→110 ms(0.00%), showbench46 365→360 ms(−1.37% (노이즈/layout)), opt-bench 23→23 ms(0.00%), mapbench 19→19 ms(0.00%), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.67-len-0.68.md`](../vi/nang-cap-0.67-len-0.68.md).

## 역사: `v0.67.0`(2026-12-26 릴리스)

인수 없는 `.is_empty()` 빠른 경로(`eval_call` helper `#[inline(never)] is_empty_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1158`, `ADR-098`, API/ABI 변경 없음, `vis migrate` 없음): `str`/`list`/`map`/`set`에서 `Bool` 직접 반환, `builtin::method` 디스패치와 인수 `Vec` 제거; 다른 타입/인수 있음은 이전 경로 — VM과 동일; 테스트는 빈 값 검증; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): isemptybench 61→45 ms(−26.23%), listbench47 106→107 ms(+0.94%, 1 ms), showbench46 359→361 ms(+0.56%, 2 ms — 정직하게 보고), opt-bench 23→23 ms(0.00%), mapbench 19→19 ms(0.00%), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.66-len-0.67.md`](../vi/nang-cap-0.66-len-0.67.md).

## 역사: `v0.66.0`(2026-12-26 릴리스)

interpreter ASCII 문자열 `.len()` 고속화(`crates/vis-interp/src/interp/goi_ham.rs`, `VD-1156`, `ADR-097`, API/ABI 변경 없음, `vis migrate` 없음): 인수 없는 `.len()`의 `Value::Str` 분기를 `is_ascii() ⇒ s.len()`, 비ASCII는 `chars().count()`로 VM `try_fast_call_method`와 동일; 테스트는 Unicode `héllo`와 ASCII `abc` 검증; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): showbench46 365→359 ms(−1.64%), listbench47 110→111 ms(+0.91%, 1 ms), mapbench 19→19 ms(0.00%), opt-bench 24→23 ms(−4.17%, 1 ms 범위 밖은 정직하게 보고), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.65-len-0.66.md`](../vi/nang-cap-0.65-len-0.66.md).

## 역사: `v0.65.0`(2026-12-26 릴리스)

단일 인수 `map.get(k)`/`map.has(k)` 빠른 경로(`eval_call` helper `#[inline(never)] map_get_has_nhanh`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1154`, `ADR-096`, API/ABI 변경 없음, `vis migrate` 없음): receiver `Value::Map` + `get`/`has` + 인수 1개·named 없음이면 키를 1회 평가해 `Value::opt`/`Bool` 반환; 그 외 `builtin::method`; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): opt-bench 24→23 ms(−4.17%), listbench47 107→107 ms(0.00%), mapbench 19→19 ms(0.00%), showbench46 365→368 ms(+0.82%, 3 ms, 정직하게 보고), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.64-len-0.65.md`](../vi/nang-cap-0.64-len-0.65.md).

## 역사: `v0.64.0`(2026-12-26 릴리스)

인수 없는 `.len()` 메서드 호출 빠른 경로(`eval_call`, `crates/vis-interp/src/interp/goi_ham.rs`, `VD-1152`, `ADR-095`, API/ABI 변경 없음, `vis migrate` 없음): receiver 평가 후 `str`(Unicode scalar 수)/`bytes`/`list`/`map`/`set`에서 `Int` 직접 반환, `builtin::method` 디스패치와 인수 `Vec` 제거; 다른 타입/인수 있음은 이전 경로; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): showbench46 403→369 ms(−8.44%), listbench47 108→108 ms(0.00%), opt-bench 23→23 ms(0.00%), mapbench 19→19 ms(0.00%), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.63-len-0.64.md`](../vi/nang-cap-0.63-len-0.64.md).

## 역사: `v0.63.0`(2026-12-26 릴리스)

단순 변수 복합 대입 `x += rhs` 빠른 경로(`HStmt::Assign`의 `AssignOp::Add` + `Var(id)`, `crates/vis-interp/src/interp/stmt.rs`, `VD-1150`, `ADR-094`, API/ABI 변경 없음, `vis migrate` 없음): 존재 `t0566` → RHS 평가 → int는 `checked_add`(오버플로/다른 타입은 `builtin::bin` 폴백) → charge → `kiem_ghi_duoc` → 슬롯 쓰기 + `ghi_ngoai` 순서 유지; VM 불변; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): showbench46 416→397 ms(−4.57%), mapbench 22→19 ms(−13.64%), opt-bench 23→23 ms(0.00%), listbench47 107→108 ms(+0.93%, 1 ms), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.62-len-0.63.md`](../vi/nang-cap-0.62-len-0.63.md).

## 역사: `v0.62.0`(2026-12-26 릴리스)

10진 정수 리터럴 빠른 경로(`parse_decimal_fast`, ASCII 숫자 1..=18자리, `u64` 누적, 실패 시 `parse_int_lit` 폴백과 동일 오류 메시지) 및 `_` 없는 float 리터럴의 임시 `String` 할당 제거(`crates/vis-runtime/src/lit.rs`, `VD-1148`, `ADR-093`, API/ABI 변경 없음, `vis migrate` 없음); interpreter/VM 공유; `unsafe` 0건, 새 의존성 없음. 릴리스 바이너리 A/B(interp 21쌍): opt-bench 24→23 ms(−4.17%), mapbench 24→22 ms(−8.33%), listbench47 108→107 ms(−0.93%), showbench46 429→427 ms(−0.47%), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.61-len-0.62.md`](../vi/nang-cap-0.61-len-0.62.md).

## 역사: `v0.61.0`(2026-12-26 릴리스)

`HStmt::Assign`의 `xs[i] = v`(`list[T]`/`map[K,V]`) env 직접 쓰기(`VD-1146`, `ADR-092`, API/ABI 변경 없음, `vis migrate` 없음): index/RHS 평가와 charge 후 `env.get_mut(id)`에 `gan_chi_so`를 1회 직접 적용(`cu` clone·`tach_o`/`ghi_o` 없음), `kiem_ghi_duoc`/`ghi_ngoai`와 CoW 유지; VM 불변. 릴리스 바이너리 A/B(interp 21쌍): listbench47 125→117 ms(−6.40%), showbench46 446→422 ms(−5.38%), opt-bench/mapbench 23→24 ms(+4.35%, 1 ms 해상도). `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.60-len-0.61.md`](../vi/nang-cap-0.60-len-0.61.md).

## 역사: `v0.60.0`(2026-12-26 릴리스)

`HExpr::Interp`의 `String::with_capacity(parts.len()*8)` O(1) 용량 추정(`VD-1144`, `ADR-091`, API/ABI 변경 없음, `vis migrate` 없음): 매 평가 `parts` 순회 제거, 1회 할당 유지; 출력·순서·`show_into`·`ExprSpec`·trap 불변; VM 불변. 릴리스 바이너리 A/B(interp 11쌍): showbench46 472→428 ms(−9.32%), listbench47 116→117 ms(+0.86% 레이아웃 노이즈), opt-bench/mapbench 0.00%. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.59-len-0.60.md`](../vi/nang-cap-0.59-len-0.60.md).

## 역사: `v0.59.0`(2026-12-26 릴리스)

`HExpr::Bin`의 `int` 비교(`Eq/Ne/Lt/Le/Gt/Ge`는 `Bool` 직접) 및 음수 아닌 `%`(`checked_rem`) fast path(`VD-1142`, `ADR-090`, API/ABI 변경 없음, `vis migrate` 없음); 음수/0은 `builtin::bin` fallback으로 trap 유지; VM 불변. 릴리스 바이너리 A/B(interp 11쌍): listbench47 116→116 ms(0.00%), showbench46 461→460 ms(−0.22%), opt-bench 25→24 ms(−4.00%), mapbench 25→23 ms(−8.00%). `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.58-len-0.59.md`](../vi/nang-cap-0.58-len-0.59.md).

## 역사: `v0.58.0`(2026-12-26 릴리스)



`HExpr::Interp` 문자열 보간 버퍼를 `String::with_capacity`로 미리 할당(`VD-1140`, `ADR-089`, API/ABI 변경 없음, `vis migrate` 없음): literal.len()+1 및 보간 노드당 6바이트 추정; 출력·평가 순서·`show_into`·trap 불변; VM 불변. 릴리스 바이너리 A/B(interp 11쌍): listbench47 117→115 ms(−1.71%), showbench46 473→462 ms(−2.33%), opt-bench/mapbench 0.00%. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.57-len-0.58.md`](../vi/nang-cap-0.57-len-0.58.md).

## 역사: `v0.57.0`(2026-12-26 릴리스)



`v0.57.0`은 **아키텍처 & 성능(`worker_tick` inline guard + `worker_tick_cham`)** 릴리스(`ST-1604`..`ST-1606`, `VD-1138`, `ADR-088`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `Interp::worker_tick`은 `steps & 1023 != 0`이면 `None`, 1024 경계만 `worker_tick_cham` 호출; VM 불변. 릴리스 바이너리 A/B(interp 11쌍): listbench47 130→128 ms(−1.54%), showbench46 501→477 ms(−4.79%), opt-bench 27→26 ms(−3.70%), mapbench 25→25 ms(0.00%). `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.56-len-0.57.md`](../vi/nang-cap-0.56-len-0.57.md).

## 역사: `v0.56.0`(2026-12-26 릴리스)



`v0.56.0`은 **아키텍처 & 성능(`charge` 분리)** 릴리스(`ST-1601`..`ST-1603`, `VD-1136`, `ADR-087`, API/ABI 변경 없음, `vis migrate` 없음)입니다:`charge`를 inline fast-path + `charge_cham`으로 분리(`VD-1136`, `ADR-087`, API/ABI 변경 없음, `vis migrate` 없음); VM 불변. 릴리스 바이너리 A/B(interp 11쌍): listbench47 126→120 ms(−4.76%), showbench46 546→511 ms(−6.41%), opt-bench 31→29 ms(−6.45%), mapbench 27→25 ms(−7.41%). `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.55-len-0.56.md`](../vi/nang-cap-0.55-len-0.56.md).

## 역사: `v0.55.0`(2026-12-26 릴리스)

`v0.55.0`은 **아키텍처 & 성능(예산 꺼짐 시 `charge` 생략)** 릴리스(`ST-1598`..`ST-1600`, `VD-1134`, `ADR-086`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `Interp`가 생성 시 `budget_on` 캡처, 꺼짐이면 `charge` 즉시 `None`; VM 불변. 릴리스 바이너리 A/B(interp 11쌍): `listbench47` 129→126 ms(−2.33%), `showbench46` 532→518 ms(−2.63%), `opt-bench`/`mapbench` 0.00%. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.54-len-0.55.md`](../vi/nang-cap-0.54-len-0.55.md).

## 역사: `v0.54.0`(2026-12-26 릴리스)

`v0.54.0`은 **아키텍처 & 성능(`x = x + rhs` fast-path)** 릴리스(`ST-1595`..`ST-1597`, `VD-1132`, `ADR-085`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `HStmt::Assign`의 `x = x + rhs` fast-path, VM 불변. 릴리스 바이너리 A/B(interp 11쌍): `listbench47` 134→128 ms(−4.48%), `opt-bench` 29→28 ms(−3.45%), `showbench46`/`mapbench` 0.00%. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.53-len-0.54.md`](../vi/nang-cap-0.53-len-0.54.md).

## 역사: `v0.53.0`(2026-12-26 릴리스)

`v0.53.0`은 **아키텍처 & 성능(단일 `var` 대입 fast-path + `#[inline]` value-ops)** 릴리스(`ST-1592`..`ST-1594`, `VD-1130`, `ADR-084`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `HStmt::Assign`의 `Var(id)` `Set` fast-path, `#[inline]` `gan_chi_so`/`doc_chi_so`/`dat`/`chi_so`; VM 불변. 릴리스 바이너리 A/B(interp 9쌍): `listbench47` 141→133 ms(−5.67%), `opt-bench` 31→30 ms(−3.23%), `showbench46` −3.31%(변동 커 미주장), `mapbench` 0.00%. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.52-len-0.53.md`](../vi/nang-cap-0.52-len-0.53.md).

## 역사: `v0.52.0`(2026-12-26 릴리스)

`v0.52.0`은 **아키텍처 & 성능(`int op int` fast-path)** 릴리스(`ST-1589`..`ST-1591`, `VD-1128`, `ADR-083`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `eval.rs`의 `HExpr::Bin` `_` 분기가 `(Int, Int)`의 `Add`/`Sub`/`Mul`을 `checked_*`로 직접 `Value::Int` 반환, 오버플로/그 외는 `builtin::bin`; VM 불변. 릴리스 바이너리 A/B(interp 5쌍): `listbench47` 150→139 ms(−7.33%), `opt-bench` 31→30 ms(−3.23%), `showbench46` −0.92%(미주장), `mapbench` 0.00%. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.51-len-0.52.md`](../vi/nang-cap-0.51-len-0.52.md).

## 역사: `v0.51.0`(2026-12-26 릴리스)

`v0.51.0`은 **아키텍처 & 성능(`assign_depth` fast-path)** 릴리스(`ST-1586`..`ST-1588`, `VD-1126`, `ADR-082`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `xs[i] = v`의 기저가 `Var(id)`이고 `sym_ty[id]`가 `List(el)`/`Map(_, v)`이면 `dep = opt_depth_ty` 직접 사용, 그 외는 `assign_depth`; VM 불변. 릴리스 바이너리 A/B(interp 5쌍): `listbench47` 167→152 ms(−8.98%), `showbench46` −0.19%(노이즈), `opt-bench`/`mapbench` 0.00%. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.50-len-0.51.md`](../vi/nang-cap-0.50-len-0.51.md).

## 역사: `v0.50.0`(2026-12-26 릴리스)

`v0.50.0`은 **아키텍처 & 성능(interpreter 내부 심볼 테이블 FNV 해시)** 릴리스(`ST-1583`..`ST-1585`, `VD-1124`, `ADR-081`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `FnvMap`/`FnvSet`(`vis_core::value::Fnv`); `fns`/`lam_params`/`consts`/`const_dang`/`tags`/`sym_ty`/`fn_rets`/`mutable`/`enum_tags`/`rec_ghi`와 frame `mutable`을 FNV로; VM 불변. 릴리스 바이너리 A/B(interp 5쌍): `listbench47` 180→168 ms(−6.67%), `opt-bench` 32→31 ms(−3.12%), `mapbench` 28→27 ms(−3.57%), `showbench46` 노이즈 내. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.49-len-0.50.md`](../vi/nang-cap-0.49-len-0.50.md).

## 역사: `v0.49.0`(2026-12-26 릴리스)

`v0.49.0`은 **아키텍처 & 성능(interpreter 핫패스)** 릴리스(`ST-1580`..`ST-1582`, `VD-1122`, `ADR-080`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `vao_expr`는 `steps & 1023 == 0`일 때만 `worker_tick` 호출; `HExpr::Index`는 범위 내 `List`/`Bytes`/`Map` 빠른 경로, 그 외는 `index_of`로 trap byte-exact 유지. 릴리스 바이너리 A/B(interp 5쌍): `listbench47` 193→183 ms(−5.18%), `showbench46` 584→545 ms(−6.68%), `opt-bench` 35→32 ms(−8.57%). `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.48-len-0.49.md`](../vi/nang-cap-0.48-len-0.49.md).

## 역사: `v0.48.0`(2026-12-26 릴리스)

`v0.48.0`은 **아키텍처 & 성능(비활성 예산 fast-path)** 릴리스(`ST-1577`..`ST-1579`, `VD-1120`, `ADR-079`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `thread_local! BUDGET_ON: Cell<bool>`를 `Budget.enabled`와 동기화; 예산 꺼짐 시 `fee::charge`가 `borrow_mut` 없이 `None` 반환; `fee::charge`/`Interp::charge`에 `#[inline]`; 활성 예산/quota/trace 불변. 릴리스 바이너리 A/B(interp 5쌍, `--unlimited-budget`): `listbench47` 220→189 ms(−14.09%), `showbench46` 671→582 ms(−13.26%), `opt-bench` 39→34 ms(−12.82%), 기본 예산은 노이즈 내 회귀 없음. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.47-len-0.48.md`](../vi/nang-cap-0.47-len-0.48.md).

## 역사: `v0.47.0`(2026-12-26 릴리스)

`v0.47.0`은 **아키텍처 & 성능(interpreter `EnvMap` FNV 해시)** 릴리스(`ST-1574`..`ST-1576`, `VD-1118`, `ADR-078`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `EnvMap = HashMap<u32, Value, BuildHasherDefault<Fnv>>`, `Env = Rc<RefCell<EnvMap>>`, 생성/GC/test 갱신, VM 불변. 릴리스 바이너리 A/B(interp 5쌍): `listbench47` 251→220 ms(−12.35%), `listbench_orig` 24→21 ms(−12.50%), `showbench46` 730→667 ms(−8.63%), `jsonfloatbench46` 231→225 ms(−2.60%), `opt-bench` 42→40 ms(−4.76%). `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.46-len-0.47.md`](../vi/nang-cap-0.46-len-0.47.md).

## 역사: `v0.46.0`(2026-12-26 릴리스)

`v0.46.0`은 **아키텍처 & 성능(`Show`/JSON 포맷)** 릴리스(`ST-1571`..`ST-1573`, `VD-1116`, `ADR-077`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `Value::show_into`가 char/float/size/duration/percent/bytes를 `show_*_into`로 직접 기록; `json::float_json_into`/`Enc::so_float`가 buffer에 직접 기록; VM `fast_interp`가 `show_char_into`/`show_into` 사용; Show/JSON byte-identical. 릴리스 바이너리 A/B(5쌍): `showbench` 500,000회 VM 527→420 ms(−20.30%), interp 811→726 ms(−10.48%); `jsonfloatbench` 200,000회 VM 173→147 ms(−15.03%), interp 270→232 ms(−14.07%). `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.45-len-0.46.md`](../vi/nang-cap-0.45-len-0.46.md).

## 역사: `v0.45.0`(2026-12-26 릴리스)

`v0.45.0`은 **아키텍처 & 성능(문자열 보간)** 릴리스(`ST-1568`..`ST-1570`, `VD-1114`, `ADR-076`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `Value::show_into` 공개; interpreter frame/sync 보간이 buffer에 직접 `push_str`/`show_into`(`format!("{out}{piece}")`/임시 `v.show()` 제거); Show byte-identical, VM `fast_interp` 불변. 릴리스 바이너리 A/B(2,000,000회 `"k{i}"`, `taskset -c 2`, `--interp --time --no-cache --unlimited-budget`, 5쌍): median interp 567 → 530 ms(−6.53%), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.44-len-0.45.md`](../vi/nang-cap-0.44-len-0.45.md).

## 역사: `v0.44.0`(2026-12-26 릴리스)

`v0.44.0`은 **아키텍처 & 성능** 릴리스(`ST-1565`..`ST-1567`, `VD-1112`, `ADR-075`, API/ABI 변경 없음, `vis migrate` 없음)입니다: `stream` pull 핫 패스(`stream_pull.rs`) 리팩터 — `pull_ops(host, src, ops, span)`가 `split_last_mut`을 사용해 `enum Buoc`와 요소별 callback/`Rc` clone(`Map`/`Filter`/`FilterMap`/`TakeWhile`/`DropWhile`/`FlatMap`) 제거, 지연 의미론/`ST-1409`/trap/reentry 유지. 릴리스 바이너리 A/B(`streambench` 2000회, `taskset -c 2`, 5쌍 교차): VM 847 → 819 ms(−3.31%), interp 1894 → 1840 ms(−2.85%), stdout 일치. `API-STD = 665/35` 불변. 자세히: [`../vi/nang-cap-0.43-len-0.44.md`](../vi/nang-cap-0.43-len-0.44.md).

## 역사: `v0.43.0`(2026-12-26 릴리스)

`v0.43.0`은 **추가형** 릴리스(`ST-1562`..`ST-1564`, `VD-1110`, `ADR-074`, `vis migrate` 없음)입니다: `bytes`의 청크 2개 연산(`chunks_exact(data, size) -> list[bytes]`는 `size <= 0`에서 함수명 포함 trap `VS0501`, 빈 ⇒ `[]`, `size > len` ⇒ `[]`, 길이 `size`의 연속 청크 `floor(len/size)`개 반환 후 끝 나머지 버림, Rust `slice::chunks_exact`처럼; `rchunks(data, size) -> list[bytes]`는 `size <= 0`에서 `VS0501` trap, 빈 ⇒ `[]`, `size >= len` ⇒ `[data]`, 오른쪽→왼쪽 분할이며 왼쪽 끝 청크는 짧을 수 있음, Rust `slice::rchunks`처럼) 추가; `MAX_LIST_ELEMS` trap, 바이트 단위, 바이너리 안전, 새 상한 없음 ⇒ `API-STD = 665/35`. 자세히: [`../vi/nang-cap-0.42-len-0.43.md`](../vi/nang-cap-0.42-len-0.43.md).

## 역사: `v0.42.0`(2026-12-26 릴리스)

`v0.42.0`은 **추가형** 릴리스(`ST-1559`..`ST-1561`, `VD-1108`, `ADR-073`, `vis migrate` 없음)입니다: `bytes`의 고정 크기 청크/슬라이딩 창 2개 연산(`chunks(data, size) -> list[bytes]`는 `size <= 0`에서 함수명 포함 trap `VS0501`, 빈 ⇒ `[]`, `size >= len` ⇒ `[data]`, Rust `slice::chunks`처럼 마지막 청크는 짧을 수 있음; `windows(data, size) -> list[bytes]`는 `size <= 0`에서 `VS0501` trap, `size > len` ⇒ `[]`, 왼쪽→오른쪽 겹치는 창, Rust `slice::windows`처럼) 추가; `MAX_LIST_ELEMS` trap, 바이트 단위, 바이너리 안전, 새 상한 없음 ⇒ `API-STD = 663/35`. 자세히: [`../vi/nang-cap-0.41-len-0.42.md`](../vi/nang-cap-0.41-len-0.42.md).

## 역사: `v0.41.0`(2026-12-26 릴리스)

`v0.41.0`은 **추가형** 릴리스(`ST-1556`..`ST-1558`, `VD-1106`, `ADR-072`, `vis migrate` 없음)입니다: `bytes` 접두/접미 연산 4개(`remove_prefix`/`remove_suffix` 무오류, `strip_prefix`/`strip_suffix` `bytes?`) 추가; 바이트 단위, 바이너리 안전, 새 상한 없음 ⇒ `API-STD = 661/35`. 자세히: [`../vi/nang-cap-0.40-len-0.41.md`](../vi/nang-cap-0.40-len-0.41.md).

## 역사: `v0.40.0`(2026-12-26 릴리스)

`v0.40.0`은 **추가형** 릴리스(`ST-1553`..`ST-1555`, `VD-1104`, `ADR-071`, `vis migrate` 없음)입니다: `bytes.is_empty`(빈 ⇒ true), `bytes.repeat(data, n)`(`n < 0` trap `VS0501`, 빈 데이터 ⇒ 임의 `n >= 0`에 `b""`, 합계 > `MAX_BYTES` 10^7 trap, `str.repeat` 규약), `bytes.reverse`(바이트 순서 반전, 바이너리 안전) 추가; 비채널, 새 상한 없음 ⇒ `API-STD = 657/35`. 자세히: [`../vi/nang-cap-0.39-len-0.40.md`](../vi/nang-cap-0.39-len-0.40.md).

## 역사: `v0.39.0`(2026-12-25 릴리스)

`v0.39.0`은 **추가형** 릴리스(`ST-1550`..`ST-1552`, `VD-1102`, `ADR-070`, `vis migrate` 없음)입니다: `bytes`에 ASCII 분류 술어 6개(`is_ascii_hexdigit`/`is_ascii_lowercase`/`is_ascii_uppercase`/`is_ascii_control`/`is_ascii_graphic`/`is_ascii_punctuation`, 비어 있지 않고 모든 바이트가 해당 그룹, Rust `u8::is_ascii_*`) 추가; 바이너리 안전, 비채널, 새 상한 없음 ⇒ `API-STD = 654/35`. 자세히: [`../vi/nang-cap-0.38-len-0.39.md`](../vi/nang-cap-0.38-len-0.39.md).

## 역사: `v0.38.0`(2026-12-25 릴리스)

`v0.38.0`은 **추가형** 릴리스(`ST-1547`..`ST-1549`, `VD-1100`, `ADR-069`, `vis migrate` 없음)입니다: `bytes.is_ascii`(모든 바이트 < 0x80, 빈 ⇒ true), `bytes.is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace`(비어 있지 않고 모든 바이트가 해당 그룹; Rust `u8::is_ascii_*` 표대로, whitespace는 VT 0x0B 제외, `str.is_ascii*` 규약과 동일); 바이너리 안전, 비채널, 새 상한 없음 ⇒ `API-STD = 648/35`(`648 = 273 Result + 68 Option + 307 비채널`). 자세히: [`../vi/nang-cap-0.37-len-0.38.md`](../vi/nang-cap-0.37-len-0.38.md).

## 역사: `v0.37.0`(2026-12-25 릴리스)

`v0.37.0`은 **추가형** 릴리스(`ST-1544`..`ST-1546`, `VD-1098`, `ADR-068`, `vis migrate` 없음)입니다: `bytes.split_terminator(data, sep) -> list[bytes]`는 왼쪽→오른쪽 겹치지 않는 일치로 나누고 `data`가 `sep`로 끝나면 마지막 빈 부분을 제거합니다(Rust `str::split_terminator` 바이트 표대로; `MAX_LIST_ELEMS` 초과 trap); 바이너리 안전, 비채널, 새 상한 없음 ⇒ `API-STD = 643/35`(`643 = 273 Result + 68 Option + 302 비채널`). 자세히: [`../vi/nang-cap-0.36-len-0.37.md`](../vi/nang-cap-0.36-len-0.37.md).

## 역사: `v0.36.0`(2026-12-25 릴리스)

`v0.36.0`은 **추가형** 릴리스(`ST-1541`..`ST-1543`, `VD-1096`, `ADR-067`, `vis migrate` 없음)입니다: `bytes.split_inclusive(data, sep) -> list[bytes]`는 왼쪽→오른쪽 겹치지 않는 일치로 나누고 각 부분 끝에 `sep`를 유지(마지막 나머지 제외), Rust `str::split_inclusive` 바이트 표대로(빈 `sep`: `b"abc"` ⇒ `[b"", b"a", b"b", b"c"]`, `b""` ⇒ `[b""]`; `b"a,b,"`/`b","` ⇒ `[b"a,", b"b,"]`; 빈 `data` + 비어있지 않은 `sep` ⇒ `[]`; `MAX_LIST_ELEMS` 초과 trap); `0x00`/`0x80..=0xFF` 포함 바이너리 안전, 비채널, 새 상한 없음 ⇒ `API-STD = 642/35`(`642 = 273 Result + 68 Option + 301 비채널`). 자세히: [`../vi/nang-cap-0.35-len-0.36.md`](../vi/nang-cap-0.35-len-0.36.md).

## 역사: `v0.35.0`(2026-12-25 릴리스)

`v0.35.0`은 **추가형** 릴리스(`ST-1538`..`ST-1540`, `VD-1094`, `ADR-066`, `vis migrate` 없음)입니다: `bytes.rsplitn(data, sep, n) -> list[bytes]`는 오른쪽→왼쪽으로 최대 `n`부분으로 나눠 오른쪽→왼쪽 순서로 반환합니다(Rust `str::rsplitn` 바이트 표; 빈 `sep`는 Rust 표대로 최대 `len(data)+2`부분; `n < 0` ⇒ 함수명 포함 `VS0501` trap, `n=0` ⇒ `[]`, `n=1` ⇒ `[data]`; `MAX_LIST_ELEMS` 초과 trap); `0x00`/`0x80..=0xFF` 포함 바이너리 안전, 비채널, 새 상한 없음 ⇒ `API-STD = 641/35`(`641 = 273 Result + 68 Option + 300 비채널`). 자세히: [`../vi/nang-cap-0.34-len-0.35.md`](../vi/nang-cap-0.34-len-0.35.md).

## 역사: `v0.34.0`(2026-12-25 릴리스)

`v0.34.0`은 **추가형** 릴리스(`ST-1535`..`ST-1537`, `VD-1092`, `ADR-065`, `vis migrate` 없음)입니다: `bytes.count_ignore_ascii_case(data, needle) -> int`는 `eq_ignore_ascii_case`로 겹치지 않는 좌→우 출현 횟수를 셉니다(ASCII `A-Z`/`a-z` 접기, 기타 바이트는 `0x00`/`0x80..=0xFF` 포함 정확히 일치; 빈 `needle` ⇒ `data.len() + 1`, `b""` ⇒ `1`; 불일치/더 김 ⇒ `0`); 할당 없음, 비채널, 새 상한 없음, 바이너리 안전 ⇒ `API-STD = 640/35`(`640 = 273 Result + 68 Option + 299 비채널`). 자세히: [`../vi/nang-cap-0.33-len-0.34.md`](../vi/nang-cap-0.33-len-0.34.md).

## 역사: `v0.33.0`(2026-12-25 릴리스)

`v0.33.0`은 **추가형** 릴리스(`ST-1532`..`ST-1534`, `VD-1090`, `ADR-064`, `vis migrate` 없음)입니다: `bytes.find_ignore_ascii_case(data, needle) -> int?`는 ASCII 대소문자 무시 첫 바이트 위치를 반환(빈 needle ⇒ `Some(0)`, 더 길거나 불일치 ⇒ `None`), `bytes.contains_ignore_ascii_case(data, needle) -> bool`는 일치 여부 확인(빈 needle ⇒ `true`); 할당 없음, `0x00`/`0x80..=0xFF` 포함 바이너리 안전, 새 상한 없음 ⇒ `API-STD = 639/35`(`639 = 273 Result + 68 Option + 298 비채널`). 자세히: [`../vi/nang-cap-0.32-len-0.33.md`](../vi/nang-cap-0.32-len-0.33.md).

## 역사: `v0.32.0`(2026-12-25 릴리스)

`v0.32.0`은 **추가형** 릴리스(`ST-1529`..`ST-1531`, `VD-1088`, `ADR-063`, `vis migrate` 없음)입니다: `bytes.starts_with_ignore_ascii_case(data, prefix) -> bool`와 `bytes.ends_with_ignore_ascii_case(data, suffix) -> bool`는 ASCII 대소문자 무시로 시작/끝 검사(`A-Z`/`a-z` 접기; 기타 바이트는 `0x00`/`0x80..=0xFF` 포함 정확히 일치; 빈 prefix/suffix ⇒ `true`); 선형, 할당 없음, 비채널, 새 상한 없음 ⇒ `API-STD = 637/35`(`637 = 273 Result + 67 Option + 297 비채널`). 자세히: [`../vi/nang-cap-0.31-len-0.32.md`](../vi/nang-cap-0.31-len-0.32.md).

## 역사: `v0.31.0`(2026-12-25 릴리스)

`v0.31.0`은 **추가형** 릴리스(`ST-1526`..`ST-1528`, `VD-1086`, `ADR-062`, `vis migrate` 없음)입니다: `bytes.eq_ignore_ascii_case(a, b) -> bool`는 ASCII 대소문자 무시 비교(같은 길이, A-Z/a-z 접기, 기타 바이트는 `0x00`/`0x80..=0xFF` 포함 정확히 일치), `bytes.to_ascii_lowercase(data) -> bytes`(`A-Z`→`a-z`), `bytes.to_ascii_uppercase(data) -> bytes`(`a-z`→`A-Z`); ASCII 문자만 변환, 선형, 비채널, 새 상한 없음 ⇒ `API-STD = 635/35`(`635 = 273 Result + 67 Option + 295 비채널`). 자세히: [`../vi/nang-cap-0.30-len-0.31.md`](../vi/nang-cap-0.30-len-0.31.md).

## 역사: `v0.30.0`(2026-12-25 릴리스)

`v0.30.0`은 **추가형** 릴리스(`ST-1523`..`ST-1525`, `VD-1084`, `ADR-061`, `vis migrate` 없음)입니다: `bytes.splitn(data, sep, n) -> list[bytes]`는 최대 `n`부분으로 분할(마지막 부분은 미사용 구분자를 포함한 나머지 유지, `sep` 빈 값은 Rust `str::splitn` 바이트 표에 따름, `n=0` ⇒ `[]`, `n=1` ⇒ `[data]`), `bytes.replace_n(data, old, new, n) -> bytes`는 왼쪽부터 최대 `n`개의 비겹침 일치를 치환(`old` 빈 값은 Rust `replacen` 바이트 표에 따름, `n=0` ⇒ 복사); `n < 0` ⇒ 함수 이름이 있는 `VS0501` trap; 바이너리 안전, 상한 `MAX_LIST_ELEMS`/`MAX_BYTES` ⇒ `API-STD = 632/35`(`632 = 273 Result + 67 Option + 292 비채널`). 자세히: [`../vi/nang-cap-0.29-len-0.30.md`](../vi/nang-cap-0.29-len-0.30.md).

## 역사: `v0.29.0`(2026-12-25 릴리스)

`v0.29.0`은 **추가형** 릴리스(`ST-1520`..`ST-1522`, `VD-1082`, `ADR-060`, `vis migrate` 없음)입니다: `bytes.trim_ascii`/`bytes.trim_ascii_start`/`bytes.trim_ascii_end`는 Rust `u8::is_ascii_whitespace` ASCII 공백 집합(space/TAB/LF/FF/CR; VT 0x0B·NUL·0x85·0xA0·0x80 이상 제외)을 양 끝/시작/끝에서 제거; 선형, 바이너리 안전, 비채널, 새 리소스 상한 없음 ⇒ `API-STD = 630/35`(`630 = 273 Result + 67 Option + 290 비채널`). 자세히: [`../vi/nang-cap-0.28-len-0.29.md`](../vi/nang-cap-0.28-len-0.29.md).

## 역사: `v0.28.0`(2026-12-25 릴리스)

`v0.28.0`은 **추가형** 릴리스(`ST-1517`..`ST-1519`, `VD-1080`, `ADR-059`, `vis migrate` 없음)입니다: `bytes.trim_start_matches`/`bytes.trim_end_matches(bytes, bytes) -> bytes`는 시작/끝에서 `pattern` 반복을 제거(빈 pattern ⇒ 원래 `data`; 불일치/더 긴 경우 ⇒ 원래 `data`; 전체 일치 ⇒ `b""`), `bytes.trim_matches(bytes, bytes) -> bytes`는 시작을 먼저 제거한 뒤 나머지 끝을 제거(교차 없음: `b"aaa"`/`b"aa"` ⇒ `b"a"`, `b"ababa"`/`b"aba"` ⇒ `b"ba"`); 모두 선형, `0x00`/`0xFF` 포함 바이너리 안전, 새 리소스 상한 없음 ⇒ `API-STD = 627/35`(`627 = 273 Result + 67 Option + 287 비채널`). 자세히: [`../vi/nang-cap-0.27-len-0.28.md`](../vi/nang-cap-0.27-len-0.28.md).

## 역사: `v0.27.0`(2026-12-25 릴리스)

`v0.27.0`은 **추가형** 릴리스(`ST-1514`..`ST-1516`, `VD-1078`, `ADR-058`, `vis migrate` 없음)입니다: `bytes.last_index_of(bytes, bytes) -> int?`는 `needle`의 마지막 바이트 오프셋(빈 needle ⇒ `Some(data.len())`; 겹침 허용 `b"aaaa"`/`b"aa"` ⇒ `Some(2)`; 불일치/더 긴 needle ⇒ `None`), `bytes.contains(bytes, bytes) -> bool`는 부분 바이트열 포함 여부(빈 needle ⇒ `true`), `bytes.count(bytes, bytes) -> int`는 왼쪽→오른쪽 비겹침 일치 횟수(빈 needle ⇒ `data.len() + 1`, `b""`/`b""` ⇒ `1`)를 반환; 세 함수 모두 할당 없음, 선형, `0x00`/`0xFF` 포함 바이너리 안전 ⇒ `API-STD = 624/35`(`624 = 273 Result + 67 Option + 284 비채널`). 자세히: [`../vi/nang-cap-0.26-len-0.27.md`](../vi/nang-cap-0.26-len-0.27.md).

## 역사: `v0.26.0`(2026-12-25 릴리스)

`v0.26.0`은 **추가형** 릴리스(`ST-1511`..`ST-1513`, `VD-1076`, `ADR-057`, `vis migrate` 없음)입니다: `bytes.trim(bytes, bytes) -> bytes`는 `data` 양 끝에서 `cutset` 바이트 집합에 속한 바이트를 모두 제거(빈 cutset ⇒ 원래 `data`, 모든 바이트가 집합에 속함 ⇒ `b""`, `0x00`/`0xFF` 포함 바이너리 안전); `bytes.trim_start`/`bytes.trim_end`는 시작/끝만 제거; 세 함수 모두 비채널, 256항목 표로 선형 시간, 새 리소스 상한 없음 ⇒ `API-STD = 621/35`(`621 = 273 Result + 66 Option + 282 비채널`). 자세히: [`../vi/nang-cap-0.25-len-0.26.md`](../vi/nang-cap-0.25-len-0.26.md).

## 역사: `v0.25.0`(2026-12-25 릴리스)

`v0.25.0`은 **추가형** 릴리스(`ST-1508`..`ST-1510`, `VD-1074`, `ADR-056`, `vis migrate` 없음)입니다: `bytes.rsplit(bytes, bytes) -> list[bytes]`는 오른쪽→왼쪽으로 분할해 역순 반환(빈 구분자 포함 Rust `rsplit` 규약; `MAX_LIST_ELEMS` 초과 ⇒ 리소스 트랩); `bytes.replace_first`/`bytes.replace_last(bytes, bytes, bytes) -> bytes`는 첫/마지막 비겹침 일치를 치환(빈 old는 시작 삽입/끝 추가; `MAX_BYTES` 초과 ⇒ 리소스 트랩) ⇒ `API-STD = 618/35`(`618 = 273 Result + 66 Option + 279 비채널`). 자세히: [`../vi/nang-cap-0.24-len-0.25.md`](../vi/nang-cap-0.24-len-0.25.md).

## 역사: `v0.24.0`(2026-12-25 릴리스)

## 역사: `v0.24.0`(2026-12-25 릴리스)

`v0.24.0`은 **추가형** 릴리스(`ST-1505`..`ST-1507`, `VD-1072`, `ADR-055`, `vis migrate` 없음)입니다: `bytes.join(list[bytes], bytes) -> bytes`는 구분자로 연결(빈 목록 ⇒ `b""`, 1개 ⇒ 복사, `MAX_BYTES` 초과 ⇒ `concat`처럼 리소스 트랩); `bytes.split_once(bytes, bytes) -> list[bytes]?`와 `bytes.rsplit_once(bytes, bytes) -> list[bytes]?`는 첫/마지막 비겹침 일치에서 `Some([prefix, suffix])` 또는 `None`으로 분할(빈 구분자는 Rust `split_once`/`rsplit_once` 규약) ⇒ `API-STD = 615/35`(`615 = 273 Result + 66 Option + 276 비채널`). 자세히: [`../vi/nang-cap-0.23-len-0.24.md`](../vi/nang-cap-0.23-len-0.24.md).

## 역사: `v0.23.0`(2026-12-25 릴리스)

## 역사: `v0.23.0`(2026-12-25 릴리스)

`v0.23.0`은 **추가형** 릴리스(`ST-1502`..`ST-1504`, `VD-1070`, `ADR-054`, `vis migrate` 없음)입니다: `bytes.split(bytes, bytes) -> list[bytes]`, `bytes.replace(bytes, bytes, bytes) -> bytes`가 `bytes`에 직접 바이너리 분할/치환을 추가(왼쪽에서 오른쪽으로 비겹침, 빈 조각 유지; 빈 구분자는 바이트별 분할; 빈 old는 각 바이트 경계에 new 삽입; `MAX_LIST_ELEMS`/`MAX_BYTES` 초과는 `concat`처럼 트랩) ⇒ `API-STD = 612/35`(`612 = 273 Result + 64 Option + 275 비채널`). 자세히: [`../vi/nang-cap-0.22-len-0.23.md`](../vi/nang-cap-0.22-len-0.23.md).

## 역사: `v0.22.0`(2026-12-25 릴리스)

`v0.22.0`은 **추가형** 릴리스(`ST-1499`..`ST-1501`, `VD-1068`, `ADR-053`, `vis migrate` 없음)입니다: `base64.encode_url_str(str) -> str`, `base64.decode_url_str(str) -> Result[str, Error]`가 `str`용 URL-safe RFC 4648 §5(패딩 없음, UTF-8 bytes)를 직접 추가; 디코딩은 `decode_url` 규칙/오류 후 엄격 UTF-8 검증(잘못된 UTF-8은 데이터 `Err(Error)`) ⇒ `API-STD = 610/35`(`610 = 273 Result + 64 Option + 273 비채널`). 자세히: [`../vi/nang-cap-0.21-len-0.22.md`](../vi/nang-cap-0.21-len-0.22.md).

## 역사: `v0.21.0`(2026-12-25 릴리스)

`v0.21.0`은 **추가형** 릴리스(`ST-1496`..`ST-1498`, `VD-1066`, `ADR-052`, `vis migrate` 없음)입니다: `compress.gzip_encode_level(bytes, int) -> Result[bytes, Error]`, `compress.zlib_encode_level(bytes, int) -> Result[bytes, Error]`, `compress.deflate_encode_level(bytes, int) -> Result[bytes, Error]`는 0..=9 압축 레벨 선택 가능(0 무압축, 9 최대, 6은 기존 `*_encode` 기본과 일치); 범위 밖은 panic 없이 데이터 `Err(Error)` `"mức nén phải trong 0..=9"` ⇒ `API-STD = 608/35`(`608 = 272 Result + 64 Option + 272 비채널`). 자세히: [`../vi/nang-cap-0.20-len-0.21.md`](../vi/nang-cap-0.20-len-0.21.md).

## 역사: `v0.20.0`(2026-12-25 릴리스)

`v0.20.0`은 **추가형** 릴리스(`ST-1493`..`ST-1495`, `VD-1064`, `ADR-051`, `vis migrate` 없음)입니다: `compress.deflate_encode(bytes) -> Result[bytes, Error]` 및 `compress.deflate_decode(bytes) -> Result[bytes, Error]`는 원시 DEFLATE(RFC 1951, zlib/gzip 헤더·체크섬 없음)를 `flate2` `DeflateEncoder`/`DeflateDecoder`(`Compression::default`)로 처리하며 압축 해제 출력은 **64 MiB**(`COMPRESS_MAX_OUTPUT_BYTES`) 제한; 손상 데이터나 한도 초과는 panic 없이 `Err(Error)`, gzip/zlib/deflate 형식 자동 감지 없음 ⇒ `API-STD = 605/35`(`605 = 269 Result + 64 Option + 272 비채널`). 자세히: [`../vi/nang-cap-0.19-len-0.20.md`](../vi/nang-cap-0.19-len-0.20.md).

## 역사: `v0.19.0`(2026-12-25 릴리스)

`v0.19.0`은 **추가형** 릴리스(`ST-1489`..`ST-1492`, `VD-1062`, `ADR-050`, `vis migrate` 없음)입니다: `base64.encode_url_bytes(bytes) -> str` 및 `base64.decode_url_bytes(str) -> Result[bytes, Error]` (RFC 4648 §5 URL-safe, padding 없음, `decode_url`과 동일한 오류) ⇒ `API-STD = 603/35`(`603 = 267 Result + 64 Option + 272 비채널`). 인코딩 최적화는 `Vec<u8>`/`from_utf8`과 256바이트 표 사용(base64 encode A/B 약 −35%/−39%, hex encode+decode 약 −20%/−9%), 출력·오류 위치 불변. 자세히: [`../vi/nang-cap-0.18-len-0.19.md`](../vi/nang-cap-0.18-len-0.19.md).

## 역사: `v0.18.0`(2026-12-25 릴리스)

`v0.18.0`은 **추가형** 릴리스(`ST-1485`..`ST-1488`, `VD-1060`, `ADR-049`, `vis migrate` 없음)입니다: `http.get_resp_bytes`/`http.get_resp_bytes_timeout`은 바이너리 GET으로 모든 HTTP 상태에서 `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}`를 반환합니다(리다이렉트 없음, 2xx gzip, cookie jar, H1/H2 sync + async reactor, cap fail-closed) ⇒ `API-STD = 601/35`(`601 = 266 Result + 64 Option + 271 비채널`). `base64` 디코드는 256바이트 조회 표로 최적화(padding/끝 비트 규칙·오류 동일; 16 KB × 1000 A/B: interp 89→21 ms, VM 85→20 ms, 약 −76%). 자세히: [`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md).

## 역사: `v0.17.0`(2026-12-25 릴리스)

`v0.17.0`은 **추가형** 릴리스(`ST-1482`..`ST-1484`, `VD-1058`, `vis migrate` 없음)입니다: `http.request_bytes`/`http.request_bytes_timeout`은 바이너리 `bytes` 요청 본문(8 MiB 제한)을 받아 모든 HTTP 상태에서 `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}`를 반환합니다(리다이렉트 없음, H1/H2 sync + async reactor `DayDuBytes`, cap fail-closed). `API-STD = 599/35`(`599 = 264 Result + 64 Option + 271 비채널`). 비목표: `request_bytes` 리다이렉트/스트리밍 본문, 바이너리 multipart, `get_bytes*` GET 전용, TLS/HTTP2 서버, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, std named/default 인자, coherence/orphan, 플러그인 bytes streaming, DAP/coverage, ViShell job control; soak 24h 미실행. 자세히: [`../vi/nang-cap-0.16-len-0.17.md`](../vi/nang-cap-0.16-len-0.17.md).

## 역사: `v0.16.0`(2026-12-25 릴리스)

역사 `v0.16.0`은 **추가형** 릴리스(`ST-1449`..`ST-1479`, `VD-1056`, `vis migrate` 없음)입니다: `http.get_bytes`/`http.get_bytes_timeout` 바이너리 GET(원시 바이트, 리다이렉트 최대 5회, cookie jar, gzip, 8 MiB 제한, sync + async reactor); `http.parse_multipart` UTF-8 텍스트 파서(RFC 2046 boundary, `filename*` RFC 5987, obs-fold, header CTL 거부); `stream.fold` VM, `json.get_path*`, `toml.decode`, `toml.encode` 성능 최적화; INI 왕복 버그 2건 수정; `vis lint --fix`의 L003 단일 행 삭제; `vis-state-check` 고정 상수 검사. 비목표: 바이너리 multipart, `get_bytes*` status/headers, TLS/HTTP2 서버, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, std named/default 인자, coherence/orphan, 플러그인 bytes streaming, DAP/coverage, ViShell job control; soak 24h 미실행. 자세히: [`../vi/nang-cap-0.15-len-0.16.md`](../vi/nang-cap-0.15-len-0.16.md).


## `v0.14.0`의 새 기능 (2026-12-19 릴리스)

`v0.14.0`은 **추가형** 릴리스(`ST-1393`, `VD-1010`/`VD-1011`)로 일등 시각 타입, IANA/DST 시간대, TOML local date-time에 집중했습니다. 기존 API는 삭제/변경되지 않았습니다(`API-STD` 502 → **34개 모듈 565개 함수**, `565 = 248 Result + 64 Option + 253 비채널`, `API-CODES`는 59 유지).

- **7개 일등 내장 타입**(`Value::Time(Rc<TimeValue>)`, `Value` 32B 유지): `Instant`(UTC 에포크 ms), `DateTime`(instant + 고정 오프셋 ±23:59), `TimeZone`(`Utc`/고정 오프셋/IANA 이름), `ZonedDateTime`(instant + `TimeZone` + 현재 오프셋), `PlainDate`, `PlainTime`, `PlainDateTime`(시간대 없는 민간 날짜/시각). ms 정밀도, 전진 그레고리력 `0000..=9999`, `==`/`!=`, `cmp`/`hash`, `show`/`str`(정규 형식), worker 전송용 `SendValue::Time`; 잘못된 타입 대입은 정적 `VS0412`. `PlainDateTime.epoch_ms()`/`from_ms()`는 민간 시각을 UTC로 간주; `DateTime`은 `-00:00` 부호를 보존하지 않음.
- **`std/time`에 63개 함수 추가**(22 → 85): `Instant` 6, `DateTime` 10, `TimeZone` 6, `ZonedDateTime` 13, `PlainDate` 9, `PlainTime` 8, `PlainDateTime` 11. `time_method_alias`의 짧은 메서드 문법(`d.format()`, `i.epoch_ms()`, `zdt.format()`, `pd.add_days(1)`, `p.in_zone(z, "reject")` 등)은 타입 검사와 런타임이 일치하며 전체 `time.*` 호출도 그대로 사용 가능합니다.
- **명시적 DST gap/fold 정책**: `zoned_from_plain(pdt, zone, policy)`(및 `pdt.in_zone(zone, policy)`)는 `reject|earlier|later|compatible`를 받습니다. **gap**(봄 앞당김으로 존재하지 않는 현지 시각): `reject` ⇒ `Err`, `earlier` = 가장 이른 instant, `later`/`compatible` = 가장 늦은 instant. **fold**(가을 뒤로 돌림으로 중복되는 현지 시각): `reject` ⇒ `Err`, `earlier`/`compatible` = 가장 이른 instant, `later` = 가장 늦은 instant. `zoned_start_of_day`는 `compatible` 사용.
- **IANA tzdb 제공자**: `/usr/share/zoneinfo` 우선, `VIS_TZDIR` 다음 `TZDIR`(절대 경로)로 재정의, TZif v1–v4 검증, 스레드별 캐시 32개. 네이티브 대상은 시스템 제공자가 없거나 실패할 때 **33개 주요 IANA 시간대 내장 폴백**을 사용(Windows/최소 구성용). WASM은 표를 내장하지 않음(gzip 1.90 MiB 예산, 1.80 MiB 초과 시 경고; `ST-1403` 현재 1,335,798 B): UTC, 고정 오프셋 또는 `VIS_TZDIR` 사용; tzdb 없음 ⇒ `Err`.
- **TOML local date/time/local date-time**: `std/toml`은 local date-time(`1979-05-27T07:32:00`, 공백은 `T`로 정규화), local date(`1979-05-27`), local time(`07:32:00`)을 `Json.Str`의 정규 문자열로 decode/encode하며 소수부 최대 9자리를 보존합니다. 유효한 날짜/시각 문자열은 encode 시 따옴표 없이 출력됩니다.

**`v0.14.0`의 솔직한 한계**: 전체 Temporal은 아님(7개 타입만, ms, 연도 `0000..=9999`, 그레고리력만, 새 타입용 사용자 지정 형식 문자열 없음); `PlainDateTime.epoch_ms()`/`from_ms()`는 민간 시각을 UTC로 간주; `DateTime`은 `-00:00` 미보존; TZif 파서는 여전히 부분 집합(POSIX TZ footer 기본만); 내장 폴백은 네이티브 33개 시간대만; WASM에서 tzdb 없으면 `Err`; `sleep_ms`는 여전히 동기. `KE-HOACH-0.14.0.md`의 더 넓은 강화/동시성/HTTP/플러그인 런타임 항목은 이번 릴리스에 포함되지 않으며 soak 24h/fuzz 8h도 미실행, `1.0.0` 태그 없음. 자세한 내용은 [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md).

- **역사: `v0.15.0`/`v0.16.0`까지의 추가(`ST-1418`, 0.15-2B)**: `std/sync`에 14개 함수 — `AtomicInt`/`AtomicBool`(`new/load/store/add/sub/swap/cas`, `Ordering::SeqCst`; `store`는 이전 값 반환)과 closure-scoped `Mutex`/`RwLock`/`Once`/`WaitGroup`/`Semaphore`(`mutex_new`/`mutex_with`, `rwlock_new`/`rwlock_read`/`rwlock_write`, `once_new`/`once_with`, `waitgroup_new`/`waitgroup_add`/`waitgroup_done`/`waitgroup_wait`, `semaphore_new`/`semaphore_available`/`semaphore_with`; trap에서도 RAII 해제, 비-poison, 같은 스레드 재진입은 `Err`, callback `Pending`은 trap, `once_with` 실패 시 재시도 위해 리셋, semaphore permit RAII 반환·유한 timeout, `ST-1429`에서 32바이트 키 BLAKE3 keyed `crypto.blake3_keyed`/`blake3_keyed_bytes` 추가). `v0.16.0`: **35개 모듈 597개 함수**(`597 = 262 Result + 64 Option + 271 비채널`. `ST-1433`에서 `http.sse(stream[str]) -> HttpResp` 추가(chunked `text/event-stream`, 이벤트별 지연 기록, `HEAD`는 스트림을 당기지 않음); `ST-1449`에서 `http.parse_multipart(content_type, body) -> Result[list[map[str, str]], Error]` 추가(RFC 2046 boundary + `Content-Disposition` form-data, 텍스트 부분만, 부분당 헤더 64 KiB/100개, 최대 1024부분, 헤더당 매개변수 64개, body 8 MiB 제한; `ST-1461`에서 `filename*` RFC 5987 UTF-8(`filename`보다 우선)과 obs-fold 줄 이어붙이기 지원, 이진 부분은 미지원); `ST-1452`에서 `http.get_bytes`/`http.get_bytes_timeout` 추가(원시 `bytes`, 2xx만, 리다이렉트 최대 5회, gzip, 8 MiB 제한, async frame에서도 공유 reactor state machine으로 동작). `ST-1482`에서 `http.request_bytes`/`http.request_bytes_timeout` 추가(바이너리 request body, 모든 HTTP 상태에서 `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` 반환, 리다이렉트 없음, H1/H2 sync + async reactor) ⇒ **599개 함수 / 35개 모듈**(`599 = 264 Result + 64 Option + 271 비채널`). 한계: `Mutex[T]`/`try_with` 미구현.

## 역사: `v0.13.0`의 새 기능 (2026-12-19 릴리스)

- **`std/text`**(4개 함수): `text.normalize(s, form)`은 전체 Unicode 정규화(NFC/NFD/NFKC/NFKD, 잘못된 형식은 `Err(Error)`)를 수행하고, `text.casefold(s)`는 전체 Unicode CaseFolding의 **근사** 구현(Unicode 소문자화에 `ß`/`ẞ` → `ss`, `ς` → `σ` 추가; `ﬁ`/`ﬀ` 같은 합자나 드문 호환 클래스는 병합하지 않음), `text.graphemes(s)`는 UAX #29의 **근사** 분할(결합 문자, 변형 선택자, 이모지 수정자/태그, ZWJ, 지역 표시자 국기 쌍, CRLF; HanGul jamo, Indic conjunct 재배열, 특수 keycap, GB9c 등은 표준보다 더 많은 클러스터로 나뉠 수 있는 알려진 제한), `text.word_count(s)`는 형태론 사전/단어 분리 규칙 없이 Unicode 공백으로 나눈 단어 수를 셉니다.
- **`std/compress`**(9개 함수): `compress.gzip_encode`/`gzip_decode`(RFC 1952; 디코딩은 `MultiGzDecoder`를 사용해 연결된 여러 gzip 멤버 허용), `compress.zlib_encode`/`zlib_decode`(RFC 1950), `compress.deflate_encode`/`deflate_decode`(원시 DEFLATE RFC 1951, `v0.20.0`부터), `v0.21.0`부터 `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level`(레벨 0..=9, 범위 밖 ⇒ `Err(Error)`)가 `bytes`를 다룹니다. zip 폭탄 방지를 위해 압축 해제 출력은 **64 MiB**(`COMPRESS_MAX_OUTPUT_BYTES`)로 제한되며, 손상된 데이터나 한도 초과는 panic 없이 `Err(Error)`를 반환합니다.
- **`std/coll`**(5개 함수): `coll.sorted_insert(xs, item)`, `coll.sorted_remove(xs, item)`, `coll.merge_sorted(a, b)`는 `Result[list[T], Error]`를 반환합니다(정렬되지 않은 목록, `NaN`, 비교 불가 값 또는 목록 상한 초과 ⇒ `Err(Error)`; `merge_sorted`는 안정적이며 같은 값은 `a`에서 먼저 취함). `coll.rotate_left(xs, n)`/`coll.rotate_right(xs, n)`은 `list[T]`를 반환합니다(길이로 나눈 나머지 회전, 음수 `n`은 반대 방향, 빈 목록 ⇒ `[]`, panic 없음).
- **`std/testing`**(6개 함수): `testing.assert_eq`, `assert_ne`, `assert_true`, `assert_false`, `assert_ok`, `assert_err`는 `Result[(), Error]`를 반환합니다(성공 ⇒ `Ok(())`, 실패 ⇒ 데이터 `Err(Error)`, **panic/trap 없음**; 메시지는 깊이·길이 상한으로 안전하게 압축 표시).
- **`std/shell`**(6개 순수 함수, 셸을 실행하지 않음): `shell.quote_posix`, `quote_windows`, `join_posix`, `join_windows`, `split_posix`, `split_windows`는 모두 `Result[..., Error]`를 반환하며 NUL ⇒ `Err`. POSIX 인용은 안전 문자 `[A-Za-z0-9_@%+=:,./-]`; Windows 인용은 `CommandLineToArgvW`/MSVCRT 규칙(`cmd.exe` 이스케이프가 아님). `split_posix`는 확장/명령 치환을 하지 않고 줄 계속/glob/`~`도 처리하지 않습니다. `split_windows`는 공백/탭만 분리합니다.
- **역사: 기존 모듈의 `v0.13.0` 추가분**: `std/time`에 `parse_rfc3339`, `format_rfc3339`, `format_rfc3339_offset`, `add_ms`, `start_of_day`, `now_rfc3339` 추가(오프셋 필수 `Z`/`±HH:MM` 최대 ±23:59, 소수 초는 ms로 절단, 연도 `0000..=9999`; IANA 시간대/DST는 `zone_offset`/`format_rfc3339_zone`(아래)으로 지원). `std/net`에 `udp_bind`, `udp_local_addr`, `udp_send_to`, `udp_recv_from`, `udp_close`, `resolve` 추가(UDP 핸들 `U<n>`, `max_bytes` 1..=65507, `timeout_ms = 0`은 블록, 비UTF-8 ⇒ `Err`; `cap[Net]`은 bind/send/resolve에 적용). `std/crypto`에 `blake3(str) -> str` 및 `blake3_bytes(list[int]) -> Result[str, Error]` 추가(32바이트 hex, 순수 Rust; keyed/derive/XOF/SIMD 미지원). `std/toml`은 RFC 3339 offset date-time을 정규화 문자열로 decode/encode(local date/time/local date-time 미지원).
- **`std/time` IANA 시간대/DST** (2개 함수, `ST-1385`): `time.zone_offset(ms, tz) -> Result[int, Error]`는 UTC 시점 `ms`의 오프셋을 **분** 단위로 반환하고(`Asia/Tokyo` 540, `America/New_York` 겨울 -300/여름 -240, `UTC`/`utc`=0), `time.format_rfc3339_zone(ms, tz) -> Result[str, Error]`는 `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM`을 출력합니다(UTC는 `+00:00`, `Z` 미출력; 날짜/윤년 처리, `0000..=9999` 밖은 `Err`). Provider는 `/usr/share/zoneinfo` 또는 `VIS_TZDIR`/`TZDIR`(절대 경로 필수)에서 TZif v1–v4를 읽고, 64-bit 블록 우선, traversal/symlink/>1 MiB 차단, 스레드별 최대 32개 캐시; tzdb 없음/Windows/WASI ⇒ `Err`, `UTC`/`utc`는 항상 동작, `--interp`≡VM. POSIX TZ footer는 기본만 지원(미지원 footer는 마지막 transition/type 0으로 폴백, 첫 transition 전은 type 0, LMT 홀수 초는 분으로 절단). 당시(`v0.13.0`)에는 일등 시민 `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime` 타입이 아직 없었고 `std/toml` local date/time도 미지원이었음(`v0.14.0`에서 추가, 역사).
- **지연 `stream[T]` adapter** (`ST-1386`, `ST-1415`, 총 **22**개 메서드): 지연 `flat_map(fn(T) -> list[U] | stream[U])`(중첩 stream은 지연 평탄화, `ST-1423`), `take_while(fn(T) -> bool)`, `drop_while(fn(T) -> bool)`, `enumerate()`(`list.enumerate`와 같은 `tuple[int, T]` 쌍), `chain(stream|list)`, `zip(stream|list)`; 소비 `fold(init, fn(acc, x))`, `any(fn)`, `all(fn)`, `find(fn) -> T?`, `last() -> T?`, `nth(int) -> T?`, `try_collect() -> Result[list[T], E]`, `try_for_each(fn(T) -> ()) -> Result[(), E]`(`stream[Result[T,E]]`에서 `Err`를 만나면 더 끌지 않고 조기 종료). 타입 검사는 콜백/arity/타입을 확인(`VS0412`/`VS0401`), interp≡VM, GC는 새 op 처리, `Value` 32B 유지. 한계: `Iterator[T]` trait/`Iterable`/`.lazy()`/`for await` 미구현; `try_*`는 요소 `Err`만 처리(소스 오류는 trap 유지); `zip`은 짧은 쪽이 끝날 때 긴 쪽에서 요소를 하나 더 끌 수 있음.
- **`Default`/`Ord`/`Hash` derives** (`ST-1388`): 구체 및 generic `type`/`enum`이 `derives Default, Ord, Hash`를 지원; `T.default()`/`T.default[int]()`는 기본값 생성(primitive 0/false/""/…, 빈 컨테이너, `None`, `Result`는 `Ok(default T)` 우선, record 전체 필드, enum은 생성 가능한 첫 variant; `#[default]` 없음, 중첩 generic 필드 instantiation 깊은 검사 없음). `Ord`는 `cmp(self, other) -> int`(-1/0/1, 필드/variant 선언 순서 사전순, list/set/map/Option/Result/record/enum 중첩), `Hash`는 `hash(self) -> int`(FNV-1a 64-bit, 비음수 63-bit int, set/map 삽입 순서 무관); 범용 `x.cmp(y)`/`x.hash()`와 bound `[T: Ord]`/`[T: Hash]`, 사용자 `impl` 우선. `float`/`fn`/부적합 타입은 `Ord`/`Hash`에서 `VS0403`(`t0628`/`t0629`), `Default`는 `t0630`/`t0631`(`t0627`은 `cap[Env] @` 메시지로 derive용 아님); 알 수 없는 derive는 거부.
- **Profiler subset** (`ST-1390`): `vis run --profile <file>`/`--profile=<file>`은 런타임 후 한 줄 JSON(`schema_version`, `engine`, `steps`, `elapsed_us`, `exit_code`, `stdout_bytes`, `stderr_bytes`, `functions[{name,calls}]` 바이트 이름순, lambda `<lambda>`, 모듈/`$async` 접두사 제거)을 씁니다. `--dry`/`--dump-bytecode`/`--dump-deps`와 함께 쓸 수 없고, 런타임 전 오류는 파일을 쓰지 않으며, 프로그램 stdout/stderr/exit를 바꾸지 않습니다. `ST-1398`부터: worker(`--workers > 1`)와 async 진입점(`async fn main`) 호출을 `functions`에 합산; debugger DAP/coverage lcov 미포함.

- **역사: `v0.13.0`의 capability 강제와 플러그인 ABI**: 엄격 capability 모드(기본 `--strict-caps` 또는 프로그램이 어떤 cap이라도 선언한 경우)에서 `cap[Env]`/`cap[Term]`이 강제됩니다. `env.get`/`has`/`get_or`/`require`는 일치하는 `cap[Env]`(`@ "NAME"` 허용 목록 또는 맨 이름/`@ "*"`로 모든 변수)가 필요하고, `env.vars`는 허용된 항목만 반환하며, `std/term.*`와 `io.is_tty`/`io.read_line`/`io.read_stdin`은 `cap[Term]`이 필요합니다. 누락 시 변수 이름만 표시하고 `VS0604`로 trap합니다. `env.parse`, `io.eprint`/`eprintln`, `print`/stdout, `std/log`는 `cap[Term]`이 필요하지 않습니다. 플러그인 ABI는 `VIS_PLUGIN_ABI_V3 = 3`(V1/V2 호환; manifest v3 `timeout_ms`/`memory_max`/`fuel`; `fuel`은 파싱만 되고 런타임 강제는 아직 없음, `memory_max`는 정적 검사만, bytes streaming 미구현, WASI는 계속 `cap[Dir]`만 부여)입니다.

모듈은 `std/...` 이름 공간으로 묶입니다: 인수, 컬렉션, 문자열,
숫자, 시간, IO, 파일 시스템, 네트워크, 프로세스, SQLite, JSON/TOML,
정규식, 암호화 도우미 등입니다. 실패할 수 있는 함수는
`Result[T, Error]`를 반환합니다. `ST-1417`부터 내장 `Error` 레코드는 기계 판독 가능한
`kind: str`/`code: str`(기본 `"error"`/`""`, 기존 3필드 문법도 유효)을 추가로 가지며,
`Result.context`는 원본 `Error`의 `kind`/`code`를 상속합니다.

## 내재 메서드

`Option`과 `Result`는 `map`, `and_then`,
`unwrap_or`, `ok_or`, `context`, … 등 23개 메서드의 공통 코어를 공유하므로,
없음과 실패를 `null`이나 예외 없이 합성할 수 있습니다. 목록, 문자열, 맵, 집합, 스트림, 바이트는
각자의 내재 메서드를 가지고 있습니다:

```vis
let xs = [1, 2, 3, 4]
print(xs.map(x => x * x).filter(x => x > 5).sum())
print("  hello  ".trim().upper())
```

```vis
let name: str? = Some("An")
print(name.unwrap_or("친구"))
```

## 입력 읽기

```vis
use std/io

io.eprint("이름이 무엇인가요? ")
let name = match io.read_line():
    Ok(s): s.trim()
    Err(e): "친구"
print("안녕하세요, {name}!")
```

웹에서는 대신 플레이그라운드의 입력 상자에 입력을 입력하세요; 각
줄이 `io.read_line()` 호출 하나에 응답합니다.
