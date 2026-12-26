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
| 4 | [표준 라이브러리 개요](stdlib-overview.md) | 표준 라이브러리 모듈 지도 (`v0.48.0`은 665개 함수 / 35개 모듈(API 변경 없음), 역사 `v0.47.0`은 665/35, `v0.46.0`은 665/35, `v0.45.0`은 665/35, `v0.44.0`은 665/35, `v0.43.0`은 665/35, `v0.42.0`은 663/35, `v0.41.0`은 661/35, `v0.40.0`은 657/35, `v0.39.0`은 654/35, `v0.38.0`은 648/35, `v0.37.0`은 643/35, `v0.36.0`은 642/35, `v0.35.0`은 641/35, `v0.34.0`은 640/35, `v0.33.0`은 639/35, `v0.32.0`은 637/35, `v0.31.0`은 635/35, `v0.30.0`은 632/35, `v0.29.0`은 630/35, `v0.28.0`은 627/35, `v0.27.0`은 624/35, `v0.26.0`은 621/35, `v0.25.0`은 618/35, `v0.24.0`은 615/35, `v0.23.0`은 612/35, `v0.22.0`은 610/35, `v0.21.0`은 608/35, `v0.20.0`은 605/35, `v0.19.0`은 603/35, `v0.18.0`은 601/35, `v0.17.0`은 599/35, `v0.16.0`은 597/35, `v0.15.0`은 594/35, `v0.14.0`은 565/34, `v0.13.0`은 502/34, `v0.12.0`은 461/29). |
| 5 | [웹 투어](guide/tour.md) | 즉시 실행되는 23개 레슨(웹 페이지와 공용 원고). |
| 6 | [자주 하는 오류](guide/common-errors.md) | 종료 코드와 빈번한 오류(웹 페이지와 공용 원고). |

## 규범 참조

- 언어 명세: [`../SPEC.md`](../SPEC.md)
- 어휘 명세: [`../SPEC-lex.md`](../SPEC-lex.md)
- 호환성 계약: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)

## 참고

- 현재 문서화 기준 릴리스: `v0.48.0` (2026-12-26; 비활성 예산 fast-path 아키텍처 & 성능 최적화, API/ABI 변경 없음·호환성 파괴 없음; `thread_local! BUDGET_ON: Cell<bool>`를 `Budget.enabled`와 동기화, 예산 꺼짐 시 `fee::charge`가 `borrow_mut` 없이 `None`, `fee::charge`/`Interp::charge`에 `#[inline]`, 활성 예산/quota/trace 불변; 릴리스 바이너리 A/B interp 5쌍 `--unlimited-budget`: listbench47 220→189 ms(−14.09%), showbench46 671→582 ms(−13.26%), opt-bench 39→34 ms(−12.82%), 기본 예산은 노이즈 내 회귀 없음; `API-STD = 665/35` 불변; 역사 `v0.47.0 = 665/35` `EnvMap` FNV 해시, `v0.46.0 = 665/35` `Show`/JSON 임시 할당 없음, `v0.45.0 = 665/35` `show_into` 보간, `v0.44.0 = 665/35` `stream_pull` 리팩터, `v0.43.0 = 665/35` `bytes.chunks_exact`/`rchunks`, `v0.42.0 = 663/35` `bytes.chunks`/`windows`, `v0.41.0 = 661/35` `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`, `v0.40.0 = 657/35` `bytes.is_empty`/`repeat`/`reverse`; `vis migrate` 없음).
- `0.47` → `v0.48.0` 업그레이드 안내(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.47-len-0.48.md`](../vi/nang-cap-0.47-len-0.48.md). 이전 `0.46` → `v0.47.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.46-len-0.47.md`](../vi/nang-cap-0.46-len-0.47.md). 이전 `0.45` → `v0.46.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.45-len-0.46.md`](../vi/nang-cap-0.45-len-0.46.md). 이전 `0.44` → `v0.45.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.44-len-0.45.md`](../vi/nang-cap-0.44-len-0.45.md). 이전 `0.43` → `v0.44.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.43-len-0.44.md`](../vi/nang-cap-0.43-len-0.44.md). 이전 `0.42` → `v0.43.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.42-len-0.43.md`](../vi/nang-cap-0.42-len-0.43.md). 이전 `0.41` → `v0.42.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.41-len-0.42.md`](../vi/nang-cap-0.41-len-0.42.md). 이전 `0.40` → `v0.41.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.40-len-0.41.md`](../vi/nang-cap-0.40-len-0.41.md). 이전 `0.39` → `v0.40.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.39-len-0.40.md`](../vi/nang-cap-0.39-len-0.40.md). 이전 `0.38` → `v0.39.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.38-len-0.39.md`](../vi/nang-cap-0.38-len-0.39.md). 이전 `0.37` → `v0.38.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.37-len-0.38.md`](../vi/nang-cap-0.37-len-0.38.md). 이전 `0.36` → `v0.37.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.36-len-0.37.md`](../vi/nang-cap-0.36-len-0.37.md). 이전 `0.35` → `v0.36.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.35-len-0.36.md`](../vi/nang-cap-0.35-len-0.36.md). 이전 `0.34` → `v0.35.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.34-len-0.35.md`](../vi/nang-cap-0.34-len-0.35.md). 이전 `0.33` → `v0.34.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.33-len-0.34.md`](../vi/nang-cap-0.33-len-0.34.md). 이전 `0.32` → `v0.33.0`: [`../vi/nang-cap-0.32-len-0.33.md`](../vi/nang-cap-0.32-len-0.33.md). `0.31` → `v0.32.0`: [`../vi/nang-cap-0.31-len-0.32.md`](../vi/nang-cap-0.31-len-0.32.md). `0.30` → `v0.31.0`: [`../vi/nang-cap-0.30-len-0.31.md`](../vi/nang-cap-0.30-len-0.31.md). `0.29` → `v0.30.0`: [`../vi/nang-cap-0.29-len-0.30.md`](../vi/nang-cap-0.29-len-0.30.md). `0.28` → `v0.29.0`: [`../vi/nang-cap-0.28-len-0.29.md`](../vi/nang-cap-0.28-len-0.29.md). `0.27` → `v0.28.0`: [`../vi/nang-cap-0.27-len-0.28.md`](../vi/nang-cap-0.27-len-0.28.md). `0.26` → `v0.27.0`: [`../vi/nang-cap-0.26-len-0.27.md`](../vi/nang-cap-0.26-len-0.27.md). `0.25` → `v0.26.0`: [`../vi/nang-cap-0.25-len-0.26.md`](../vi/nang-cap-0.25-len-0.26.md). `0.24` → `v0.25.0`: [`../vi/nang-cap-0.24-len-0.25.md`](../vi/nang-cap-0.24-len-0.25.md). `0.23` → `v0.24.0`: [`../vi/nang-cap-0.23-len-0.24.md`](../vi/nang-cap-0.23-len-0.24.md). `0.22` → `v0.23.0`: [`../vi/nang-cap-0.22-len-0.23.md`](../vi/nang-cap-0.22-len-0.23.md). `0.21` → `v0.22.0`: [`../vi/nang-cap-0.21-len-0.22.md`](../vi/nang-cap-0.21-len-0.22.md). `0.20` → `v0.21.0`: [`../vi/nang-cap-0.20-len-0.21.md`](../vi/nang-cap-0.20-len-0.21.md). `0.19` → `v0.20.0`: [`../vi/nang-cap-0.19-len-0.20.md`](../vi/nang-cap-0.19-len-0.20.md). `0.18` → `v0.19.0`: [`../vi/nang-cap-0.18-len-0.19.md`](../vi/nang-cap-0.18-len-0.19.md). `0.17` → `v0.18.0`: [`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md). 역사 `0.16` → `v0.17.0`: [`../vi/nang-cap-0.16-len-0.17.md`](../vi/nang-cap-0.16-len-0.17.md). 역사 `0.15` → `v0.16.0`: [`../vi/nang-cap-0.15-len-0.16.md`](../vi/nang-cap-0.15-len-0.16.md). 역사 `0.14` → `v0.15.0`: [`../vi/nang-cap-0.14-len-0.15.md`](../vi/nang-cap-0.14-len-0.15.md). 역사 `0.13` → `v0.14.0`: [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md).
- [브라우저 Playground](https://viscript.vifast.org/ko/playground)에서 로컬 설치 없이 ViScript를 WebAssembly로 실행할 수 있습니다.
- 전체 문서 목록(베트남어 정본)은 [`../README.md`](../README.md)를 참조하십시오.
