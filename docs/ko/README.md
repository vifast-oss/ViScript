<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript 문서 (한국어)

[Tiếng Việt](../README.md) · [English](../en/README.md) · [日本語](../ja/README.md) · [简体中文](../zh/README.md) · **한국어**

## 범위

이 페이지는 ViScript 문서에 대한 한국어 진입점(색인)입니다. 소개용 안내 문서이며 규범적 명세 자체는 아닙니다.

## 권장 읽기 순서

| 단계 | 문서 | 목적 |
|---|---|---|
| 1 | [시작하기](guide/getting-started.md) | 설치, 첫 프로그램 실행, CLI 종료 코드 규약. |
| 2 | [문법 투어](tour.md) | 타입, `Option`/`Result`, `enum`/`match`, trait, 동시성 등 핵심 개념. |
| 3 | [CLI 참조](cli.md) | 명령 체계와 주요 플래그. |
| 4 | [표준 라이브러리 개요](stdlib-overview.md) | 표준 라이브러리 모듈 지도 (`v0.43.0`은 665개 함수 / 35개 모듈, 역사 `v0.42.0`은 663/35, `v0.41.0`은 661/35, `v0.40.0`은 657/35, `v0.39.0`은 654/35, `v0.38.0`은 648/35, `v0.37.0`은 643/35, `v0.36.0`은 642/35, `v0.35.0`은 641/35, `v0.34.0`은 640/35, `v0.33.0`은 639/35, `v0.32.0`은 637/35, `v0.31.0`은 635/35, `v0.30.0`은 632/35, `v0.29.0`은 630/35, `v0.28.0`은 627/35, `v0.27.0`은 624/35, `v0.26.0`은 621/35, `v0.25.0`은 618/35, `v0.24.0`은 615/35, `v0.23.0`은 612/35, `v0.22.0`은 610/35, `v0.21.0`은 608/35, `v0.20.0`은 605/35, `v0.19.0`은 603/35, `v0.18.0`은 601/35, `v0.17.0`은 599/35, `v0.16.0`은 597/35, `v0.15.0`은 594/35, `v0.14.0`은 565/34, `v0.13.0`은 502/34, `v0.12.0`은 461/29). |
| 5 | [웹 투어](guide/tour.md) | 즉시 실행되는 23개 레슨(웹 페이지와 공용 원고). |
| 6 | [자주 하는 오류](guide/common-errors.md) | 종료 코드와 빈번한 오류(웹 페이지와 공용 원고). |

## 규범 참조

- 언어 명세: [`../SPEC.md`](../SPEC.md)
- 어휘 명세: [`../SPEC-lex.md`](../SPEC-lex.md)
- 호환성 계약: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)

## 참고

- 현재 문서화 기준 릴리스: `v0.43.0` (2026-12-26; `bytes.chunks_exact`/`bytes.rchunks`, 추가형, 호환성 파괴 없음; `size <= 0`은 함수명 포함 trap `VS0501`, `chunks_exact`는 끝 나머지 버림, `rchunks`는 오른쪽→왼쪽 분할이며 왼쪽 끝 청크가 짧을 수 있음, `MAX_LIST_ELEMS` trap; 바이트 단위, 바이너리 안전, `API-STD = 665/35`; 역사 `v0.42.0 = 663/35` `bytes.chunks`/`windows`, `v0.41.0 = 661/35` `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`, `v0.40.0 = 657/35` `bytes.is_empty`/`repeat`/`reverse`, `v0.39.0 = 654/35` `bytes.is_ascii_*` 분류, `v0.38.0 = 648/35` `bytes.is_ascii*`, `v0.37.0 = 643/35` `bytes.split_terminator`, `v0.36.0 = 642/35` `bytes.split_inclusive`, `v0.35.0 = 641/35` `bytes.rsplitn`, `v0.34.0 = 640/35` `bytes.count_ignore_ascii_case`, `v0.33.0 = 639/35` `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case`, `v0.32.0 = 637/35` `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`, `v0.31.0 = 635/35` `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`, `v0.30.0 = 632/35` `bytes.splitn`/`replace_n`, `v0.29.0 = 630/35` `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end`, `v0.28.0 = 627/35` `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches`, `v0.27.0 = 624/35` `bytes.last_index_of`/`contains`/`count`, `v0.26.0 = 621/35` `bytes.trim`/`trim_start`/`trim_end`, `v0.25.0 = 618/35` `bytes.rsplit`/`replace_first`/`replace_last`, `v0.24.0 = 615/35` `bytes.join`/`split_once`/`rsplit_once`, `v0.23.0 = 612/35` `bytes.split`/`replace`; `vis migrate` 없음).
- `0.42` → `v0.43.0` 업그레이드 안내(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.42-len-0.43.md`](../vi/nang-cap-0.42-len-0.43.md). 이전 `0.41` → `v0.42.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.41-len-0.42.md`](../vi/nang-cap-0.41-len-0.42.md). 이전 `0.40` → `v0.41.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.40-len-0.41.md`](../vi/nang-cap-0.40-len-0.41.md). 이전 `0.39` → `v0.40.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.39-len-0.40.md`](../vi/nang-cap-0.39-len-0.40.md). 이전 `0.38` → `v0.39.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.38-len-0.39.md`](../vi/nang-cap-0.38-len-0.39.md). 이전 `0.37` → `v0.38.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.37-len-0.38.md`](../vi/nang-cap-0.37-len-0.38.md). 이전 `0.36` → `v0.37.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.36-len-0.37.md`](../vi/nang-cap-0.36-len-0.37.md). 이전 `0.35` → `v0.36.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.35-len-0.36.md`](../vi/nang-cap-0.35-len-0.36.md). 이전 `0.34` → `v0.35.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.34-len-0.35.md`](../vi/nang-cap-0.34-len-0.35.md). 이전 `0.33` → `v0.34.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.33-len-0.34.md`](../vi/nang-cap-0.33-len-0.34.md). 이전 `0.32` → `v0.33.0`: [`../vi/nang-cap-0.32-len-0.33.md`](../vi/nang-cap-0.32-len-0.33.md). `0.31` → `v0.32.0`: [`../vi/nang-cap-0.31-len-0.32.md`](../vi/nang-cap-0.31-len-0.32.md). `0.30` → `v0.31.0`: [`../vi/nang-cap-0.30-len-0.31.md`](../vi/nang-cap-0.30-len-0.31.md). `0.29` → `v0.30.0`: [`../vi/nang-cap-0.29-len-0.30.md`](../vi/nang-cap-0.29-len-0.30.md). `0.28` → `v0.29.0`: [`../vi/nang-cap-0.28-len-0.29.md`](../vi/nang-cap-0.28-len-0.29.md). `0.27` → `v0.28.0`: [`../vi/nang-cap-0.27-len-0.28.md`](../vi/nang-cap-0.27-len-0.28.md). `0.26` → `v0.27.0`: [`../vi/nang-cap-0.26-len-0.27.md`](../vi/nang-cap-0.26-len-0.27.md). `0.25` → `v0.26.0`: [`../vi/nang-cap-0.25-len-0.26.md`](../vi/nang-cap-0.25-len-0.26.md). `0.24` → `v0.25.0`: [`../vi/nang-cap-0.24-len-0.25.md`](../vi/nang-cap-0.24-len-0.25.md). `0.23` → `v0.24.0`: [`../vi/nang-cap-0.23-len-0.24.md`](../vi/nang-cap-0.23-len-0.24.md). `0.22` → `v0.23.0`: [`../vi/nang-cap-0.22-len-0.23.md`](../vi/nang-cap-0.22-len-0.23.md). `0.21` → `v0.22.0`: [`../vi/nang-cap-0.21-len-0.22.md`](../vi/nang-cap-0.21-len-0.22.md). `0.20` → `v0.21.0`: [`../vi/nang-cap-0.20-len-0.21.md`](../vi/nang-cap-0.20-len-0.21.md). `0.19` → `v0.20.0`: [`../vi/nang-cap-0.19-len-0.20.md`](../vi/nang-cap-0.19-len-0.20.md). `0.18` → `v0.19.0`: [`../vi/nang-cap-0.18-len-0.19.md`](../vi/nang-cap-0.18-len-0.19.md). `0.17` → `v0.18.0`: [`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md). 역사 `0.16` → `v0.17.0`: [`../vi/nang-cap-0.16-len-0.17.md`](../vi/nang-cap-0.16-len-0.17.md). 역사 `0.15` → `v0.16.0`: [`../vi/nang-cap-0.15-len-0.16.md`](../vi/nang-cap-0.15-len-0.16.md). 역사 `0.14` → `v0.15.0`: [`../vi/nang-cap-0.14-len-0.15.md`](../vi/nang-cap-0.14-len-0.15.md). 역사 `0.13` → `v0.14.0`: [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md).
- [브라우저 Playground](https://viscript.vifast.org/ko/playground)에서 로컬 설치 없이 ViScript를 WebAssembly로 실행할 수 있습니다.
- 전체 문서 목록(베트남어 정본)은 [`../README.md`](../README.md)를 참조하십시오.
