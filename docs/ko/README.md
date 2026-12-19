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
| 4 | [표준 라이브러리 개요](stdlib-overview.md) | 표준 라이브러리 모듈 지도 (`v0.14.0`은 565개 함수 / 34개 모듈, 역사 `v0.13.0`은 502/34, `v0.12.0`은 461/29). |
| 5 | [웹 투어](guide/tour.md) | 즉시 실행되는 23개 레슨(웹 페이지와 공용 원고). |
| 6 | [자주 하는 오류](guide/common-errors.md) | 종료 코드와 빈번한 오류(웹 페이지와 공용 원고). |

## 규범 참조

- 언어 명세: [`../SPEC.md`](../SPEC.md)
- 어휘 명세: [`../SPEC-lex.md`](../SPEC-lex.md)
- 호환성 계약: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)

## 참고

- 현재 문서화 기준 릴리스: `v0.14.0` (2026-12-19; 추가형, 호환성 파괴 없음; 일등 시각 타입 `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime`, 63개 `std/time` 함수 추가, `API-STD = 565/34`, DST gap/fold 정책, IANA tzdb + 네이티브용 33개 시간대 내장 폴백, TOML local date/time/local date-time; 역사 `v0.13.0 = 502/34`는 실제 `ref[T]`/`weak[T]`, `defer`, 플러그인 ABI v3, `cap[Env]`/`cap[Term]` 강제, `vis lint`/JUnit/SARIF/snapshot/profile, REPL/LSP auto-import, 지연 stream, derives, IANA/DST 등; `v0.12.0 = 461/29`). 한국어판은 `docs/ko/`, 영어판은 `docs/en/`, 베트남어 정본은 `docs/README.md`에 있습니다. 자세한 내용은 [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md)를 참조하십시오.
- `0.13` → `v0.14.0` 업그레이드 안내(2026-12-19 릴리스, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md). 역사 `0.12` → `v0.13.0`: [`../vi/nang-cap-0.12-len-0.13.md`](../vi/nang-cap-0.12-len-0.13.md).
- [브라우저 Playground](https://viscript.vifast.org/ko/playground)에서 로컬 설치 없이 ViScript를 WebAssembly로 실행할 수 있습니다.
- 전체 문서 목록(베트남어 정본)은 [`../README.md`](../README.md)를 참조하십시오.
