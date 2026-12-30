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
| 4 | [표준 라이브러리 개요](stdlib-overview.md) | 표준 라이브러리 모듈 지도 (`v0.56.0`은 665개 함수 / 35개 모듈(API 변경 없음), 역사 `v0.55.0`은 665/35, `v0.51.0`은 665/35, `v0.49.0`은 665/35, `v0.48.0`은 665/35, `v0.47.0`은 665/35, `v0.46.0`은 665/35, `v0.45.0`은 665/35, `v0.44.0`은 665/35, `v0.43.0`은 665/35, `v0.42.0`은 663/35, `v0.41.0`은 661/35, `v0.40.0`은 657/35, `v0.39.0`은 654/35, `v0.38.0`은 648/35, `v0.37.0`은 643/35, `v0.36.0`은 642/35, `v0.35.0`은 641/35, `v0.34.0`은 640/35, `v0.33.0`은 639/35, `v0.32.0`은 637/35, `v0.31.0`은 635/35, `v0.30.0`은 632/35, `v0.29.0`은 630/35, `v0.28.0`은 627/35, `v0.27.0`은 624/35, `v0.26.0`은 621/35, `v0.25.0`은 618/35, `v0.24.0`은 615/35, `v0.23.0`은 612/35, `v0.22.0`은 610/35, `v0.21.0`은 608/35, `v0.20.0`은 605/35, `v0.19.0`은 603/35, `v0.18.0`은 601/35, `v0.17.0`은 599/35, `v0.16.0`은 597/35, `v0.15.0`은 594/35, `v0.14.0`은 565/34, `v0.13.0`은 502/34, `v0.12.0`은 461/29). |
| 5 | [웹 투어](guide/tour.md) | 즉시 실행되는 23개 레슨(웹 페이지와 공용 원고). |
| 6 | [자주 하는 오류](guide/common-errors.md) | 종료 코드와 빈번한 오류(웹 페이지와 공용 원고). |

## 규범 참조

- 언어 명세: [`../SPEC.md`](../SPEC.md)
- 어휘 명세: [`../SPEC-lex.md`](../SPEC-lex.md)
- 호환성 계약: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)

## 참고

- 현재 문서화 기준 릴리스: `v0.91.0` (2026-12-30; 대형 기능 릴리스: `std/decimal` 16개 정확한 소수 함수, 바이너리 HTTP multipart `parse_multipart_bytes`/`multipart_encode`, 리디렉션 GET bytes `get_resp_bytes_redirect*`, `break`/`continue` 루프 레이블; 추가형·호환성 파괴 없음; `API-STD = 685/36`; `vis migrate` 없음).
- `0.90` → `v0.91.0` 업그레이드 안내(릴리스됨 2026-12-30, 베트남어, `std/decimal`, 바이너리 multipart, 리디렉션 GET bytes, 루프 레이블, `API-STD 685/36` 불변, `vis migrate` 없음): [`../vi/nang-cap-0.90-tinh-nang-0.91.md`](../vi/nang-cap-0.90-tinh-nang-0.91.md).
- `0.89` → `v0.91.0` 업그레이드 안내(릴리스됨 2026-12-26, 베트남어, `bytes`의 `eq_ignore_ascii_case`/`strip_*`/`remove_*`/`to_ascii_*` 빠른 경로 확장, `API-STD 665/35` 불변, `vis migrate` 없음): [`../vi/nang-cap-0.89-baffix-0.90.md`](../vi/nang-cap-0.89-baffix-0.90.md).
- `0.88` → `v0.89.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 2인수 `str.replace`/`replace_first`/`replace_last` 빠른 경로, `API-STD 665/35` 불변, `vis migrate` 없음): [`../vi/nang-cap-0.88-replace-0.89.md`](../vi/nang-cap-0.88-replace-0.89.md).
- `0.87` → `v0.88.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 인수 없는 `map.keys`/`values`, `list.reverse`, `bytes.hex`/`list`/`reverse` 빠른 경로, `API-STD 665/35` 불변, `vis migrate` 없음): [`../vi/nang-cap-0.87-coll-0.88.md`](../vi/nang-cap-0.87-coll-0.88.md).
- `0.86` → `v0.87.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, `str` 빠른 경로 통합과 `split`/`trim_matches`/`lines`/`split_whitespace`, `API-STD 665/35` 불변, `vis migrate` 없음): [`../vi/nang-cap-0.86-misc-0.87.md`](../vi/nang-cap-0.86-misc-0.87.md).
- `0.85` → `v0.86.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, `str`의 `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches` 빠른 경로 확장, `API-STD 665/35` 불변, `vis migrate` 없음): [`../vi/nang-cap-0.85-split-0.86.md`](../vi/nang-cap-0.85-split-0.86.md).
- `0.84` → `v0.85.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 단일 인수 `str`의 `find`/`rfind`/`count`/`strip_prefix`/`strip_suffix` 빠른 경로 확장, `API-STD 665/35` 불변, `vis migrate` 없음): [`../vi/nang-cap-0.84-str-0.85.md`](../vi/nang-cap-0.84-str-0.85.md).
- `0.83` → `v0.84.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 단일 인수 `list`/`map`/`bytes` 조회 빠른 경로, `API-STD 665/35` 불변, `vis migrate` 없음): [`../vi/nang-cap-0.83-lookup-0.84.md`](../vi/nang-cap-0.83-lookup-0.84.md).
- `0.81` → `v0.83.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, `bytes.index_of`/`count` 빠른 경로 확장, `vis migrate` 없음): [`../vi/nang-cap-0.82-bidx-0.83.md`](../vi/nang-cap-0.82-bidx-0.83.md).
- `0.81` → `v0.82.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 단일 인수 `bytes` 조건자군 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.81-bytes-0.82.md`](../vi/nang-cap-0.81-bytes-0.82.md).
- `0.79` → `v0.81.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 무인수 `str.parse_int`/`str.parse_float`/`str.parse_bool` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.80-parse-0.81.md`](../vi/nang-cap-0.80-parse-0.81.md).
- `0.79` → `v0.80.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 무인수 `str.byte_len`/`str.char_count`/`str.reverse` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.79-meta-0.80.md`](../vi/nang-cap-0.79-meta-0.80.md).
- `0.78` → `v0.79.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 무인수 `str.upper`/`str.lower` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.78-upper-0.79.md`](../vi/nang-cap-0.78-upper-0.79.md).
- `0.77` → `v0.78.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 무인수 `str.trim`/`trim_start`/`trim_end` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.77-trim-0.78.md`](../vi/nang-cap-0.77-trim-0.78.md).
- `0.76` → `v0.77.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 무인수 `str` 조건자군 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.76-pred-0.77.md`](../vi/nang-cap-0.76-pred-0.77.md).
- `0.75` → `v0.76.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 무인수 `str.is_ascii()` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.75-isascii-0.76.md`](../vi/nang-cap-0.75-isascii-0.76.md).
- `0.74` → `v0.75.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 단일 인수 `str.starts_with`/`ends_with` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.74-prefix-0.75.md`](../vi/nang-cap-0.74-prefix-0.75.md).
- `0.73` → `v0.74.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 단일 인수 `str.contains(sub)` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.73-contains-0.74.md`](../vi/nang-cap-0.73-contains-0.74.md).
- `0.72` → `v0.73.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, `StdId::from_name`을 통한 `sig_of(std/*)` O(1) 조회, `vis migrate` 없음): [`../vi/nang-cap-0.72-std-lookup-0.73.md`](../vi/nang-cap-0.72-std-lookup-0.73.md).
- `0.71` → `v0.72.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 단일 인수 `set.add(v)`/`set.remove(v)` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.71-set-add-0.72.md`](../vi/nang-cap-0.71-set-add-0.72.md).
- `0.70` → `v0.71.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, 단일 인수 `list.push(v)` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.70-push-0.71.md`](../vi/nang-cap-0.70-push-0.71.md).
- `0.69` → `v0.70.0` 업그레이드 안내(이전 릴리스 2026-12-26, 베트남어, `call_hfn_than` 임시 `Vec` 풀, `vis migrate` 없음): [`../vi/nang-cap-0.69-pool-0.70.md`](../vi/nang-cap-0.69-pool-0.70.md).
- `0.68` → `v0.69.0` 업그레이드 안내(릴리스됨 2026-12-26, 베트남어, 단일 인수 `set.union/intersect/diff` + `set` helper 공통화, `vis migrate` 없음): [`../vi/nang-cap-0.68-set-0.69.md`](../vi/nang-cap-0.68-set-0.69.md).
- `0.66` → `v0.68.0` 업그레이드 안내(릴리스됨 2026-12-26, 베트남어, 단일 인수 `set.has(k)` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.67-len-0.68.md`](../vi/nang-cap-0.67-len-0.68.md).
- `0.66` → `v0.67.0` 업그레이드 안내(릴리스됨 2026-12-26, 베트남어, 인수 없는 `.is_empty()` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.66-len-0.67.md`](../vi/nang-cap-0.66-len-0.67.md).
- `0.65` → `v0.66.0` 업그레이드 안내(릴리스됨 2026-12-26, 베트남어, ASCII 문자열 `.len()` 고속화, `vis migrate` 없음): [`../vi/nang-cap-0.65-len-0.66.md`](../vi/nang-cap-0.65-len-0.66.md).
- `0.64` → `v0.65.0` 업그레이드 안내(릴리스됨 2026-12-26, 베트남어, 단일 인수 `map.get`/`has` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.64-len-0.65.md`](../vi/nang-cap-0.64-len-0.65.md).
- `0.63` → `v0.64.0` 업그레이드 안내(릴리스됨 2026-12-26, 베트남어, 인수 없는 `.len()` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.63-len-0.64.md`](../vi/nang-cap-0.63-len-0.64.md).
- `0.62` → `v0.63.0` 업그레이드 안내(릴리스됨 2026-12-26, 베트남어, 단순 변수 복합 대입 `x += rhs` 빠른 경로, `vis migrate` 없음): [`../vi/nang-cap-0.62-len-0.63.md`](../vi/nang-cap-0.62-len-0.63.md).
- `0.61` → `v0.62.0` 업그레이드 안내(릴리스됨 2026-12-26, 베트남어, 10진 정수 리터럴 빠른 경로 + `_` 없는 float 임시 할당 제거, `vis migrate` 없음): [`../vi/nang-cap-0.61-len-0.62.md`](../vi/nang-cap-0.61-len-0.62.md).
- `0.60` → `v0.61.0` 업그레이드 안내(2026-12-26, 베트남어, `xs[i]=v` env 직접 쓰기, `vis migrate` 없음): [`../vi/nang-cap-0.60-len-0.61.md`](../vi/nang-cap-0.60-len-0.61.md).
- `0.59` → `v0.60.0` 업그레이드 안내(2026-12-26, 이전 릴리스, `HExpr::Interp` O(1) 용량 추정, `vis migrate` 없음): [`../vi/nang-cap-0.59-len-0.60.md`](../vi/nang-cap-0.59-len-0.60.md).
- `0.56` → `v0.57.0` 업그레이드 안내(2026-12-26, 이전 릴리스, `worker_tick` 분리, `vis migrate` 없음): [`../vi/nang-cap-0.56-len-0.57.md`](../vi/nang-cap-0.56-len-0.57.md).
- `0.55` → `v0.56.0` 업그레이드 안내(2026-12-26, 이전 릴리스, `charge` 분리, `vis migrate` 없음): [`../vi/nang-cap-0.55-len-0.56.md`](../vi/nang-cap-0.55-len-0.56.md).
- `0.54` → `v0.55.0` 업그레이드 안내(2026-12-26, 베트남어, 예산 꺼짐 시 `charge` 생략, `vis migrate` 없음): [`../vi/nang-cap-0.54-len-0.55.md`](../vi/nang-cap-0.54-len-0.55.md).
- `0.53` → `v0.54.0` 업그레이드 안내(2026-12-26, 베트남어, `x = x + rhs` fast-path, `vis migrate` 없음): [`../vi/nang-cap-0.53-len-0.54.md`](../vi/nang-cap-0.53-len-0.54.md). 이전 `0.52` → `v0.53.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.52-len-0.53.md`](../vi/nang-cap-0.52-len-0.53.md). 이전 `0.51` → `v0.52.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.51-len-0.52.md`](../vi/nang-cap-0.51-len-0.52.md). 이전 `0.50` → `v0.51.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.50-len-0.51.md`](../vi/nang-cap-0.50-len-0.51.md). 이전 `0.49` → `v0.50.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.49-len-0.50.md`](../vi/nang-cap-0.49-len-0.50.md). 이전 `0.48` → `v0.49.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.48-len-0.49.md`](../vi/nang-cap-0.48-len-0.49.md). 이전 `0.47` → `v0.48.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.47-len-0.48.md`](../vi/nang-cap-0.47-len-0.48.md). 이전 `0.46` → `v0.47.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.46-len-0.47.md`](../vi/nang-cap-0.46-len-0.47.md). 이전 `0.45` → `v0.46.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.45-len-0.46.md`](../vi/nang-cap-0.45-len-0.46.md). 이전 `0.44` → `v0.45.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.44-len-0.45.md`](../vi/nang-cap-0.44-len-0.45.md). 이전 `0.43` → `v0.44.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.43-len-0.44.md`](../vi/nang-cap-0.43-len-0.44.md). 이전 `0.42` → `v0.43.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.42-len-0.43.md`](../vi/nang-cap-0.42-len-0.43.md). 이전 `0.41` → `v0.42.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.41-len-0.42.md`](../vi/nang-cap-0.41-len-0.42.md). 이전 `0.40` → `v0.41.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.40-len-0.41.md`](../vi/nang-cap-0.40-len-0.41.md). 이전 `0.39` → `v0.40.0`(2026-12-26, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.39-len-0.40.md`](../vi/nang-cap-0.39-len-0.40.md). 이전 `0.38` → `v0.39.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.38-len-0.39.md`](../vi/nang-cap-0.38-len-0.39.md). 이전 `0.37` → `v0.38.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.37-len-0.38.md`](../vi/nang-cap-0.37-len-0.38.md). 이전 `0.36` → `v0.37.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.36-len-0.37.md`](../vi/nang-cap-0.36-len-0.37.md). 이전 `0.35` → `v0.36.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.35-len-0.36.md`](../vi/nang-cap-0.35-len-0.36.md). 이전 `0.34` → `v0.35.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.34-len-0.35.md`](../vi/nang-cap-0.34-len-0.35.md). 이전 `0.33` → `v0.34.0`(2026-12-25, 베트남어, `vis migrate` 없음): [`../vi/nang-cap-0.33-len-0.34.md`](../vi/nang-cap-0.33-len-0.34.md). 이전 `0.32` → `v0.33.0`: [`../vi/nang-cap-0.32-len-0.33.md`](../vi/nang-cap-0.32-len-0.33.md). `0.31` → `v0.32.0`: [`../vi/nang-cap-0.31-len-0.32.md`](../vi/nang-cap-0.31-len-0.32.md). `0.30` → `v0.31.0`: [`../vi/nang-cap-0.30-len-0.31.md`](../vi/nang-cap-0.30-len-0.31.md). `0.29` → `v0.30.0`: [`../vi/nang-cap-0.29-len-0.30.md`](../vi/nang-cap-0.29-len-0.30.md). `0.28` → `v0.29.0`: [`../vi/nang-cap-0.28-len-0.29.md`](../vi/nang-cap-0.28-len-0.29.md). `0.27` → `v0.28.0`: [`../vi/nang-cap-0.27-len-0.28.md`](../vi/nang-cap-0.27-len-0.28.md). `0.26` → `v0.27.0`: [`../vi/nang-cap-0.26-len-0.27.md`](../vi/nang-cap-0.26-len-0.27.md). `0.25` → `v0.26.0`: [`../vi/nang-cap-0.25-len-0.26.md`](../vi/nang-cap-0.25-len-0.26.md). `0.24` → `v0.25.0`: [`../vi/nang-cap-0.24-len-0.25.md`](../vi/nang-cap-0.24-len-0.25.md). `0.23` → `v0.24.0`: [`../vi/nang-cap-0.23-len-0.24.md`](../vi/nang-cap-0.23-len-0.24.md). `0.22` → `v0.23.0`: [`../vi/nang-cap-0.22-len-0.23.md`](../vi/nang-cap-0.22-len-0.23.md). `0.21` → `v0.22.0`: [`../vi/nang-cap-0.21-len-0.22.md`](../vi/nang-cap-0.21-len-0.22.md). `0.20` → `v0.21.0`: [`../vi/nang-cap-0.20-len-0.21.md`](../vi/nang-cap-0.20-len-0.21.md). `0.19` → `v0.20.0`: [`../vi/nang-cap-0.19-len-0.20.md`](../vi/nang-cap-0.19-len-0.20.md). `0.18` → `v0.19.0`: [`../vi/nang-cap-0.18-len-0.19.md`](../vi/nang-cap-0.18-len-0.19.md). `0.17` → `v0.18.0`: [`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md). 역사 `0.16` → `v0.17.0`: [`../vi/nang-cap-0.16-len-0.17.md`](../vi/nang-cap-0.16-len-0.17.md). 역사 `0.15` → `v0.16.0`: [`../vi/nang-cap-0.15-len-0.16.md`](../vi/nang-cap-0.15-len-0.16.md). 역사 `0.14` → `v0.15.0`: [`../vi/nang-cap-0.14-len-0.15.md`](../vi/nang-cap-0.14-len-0.15.md). 역사 `0.13` → `v0.14.0`: [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md).
- [브라우저 Playground](https://viscript.vifast.org/ko/playground)에서 로컬 설치 없이 ViScript를 WebAssembly로 실행할 수 있습니다.
- 전체 문서 목록(베트남어 정본)은 [`../README.md`](../README.md)를 참조하십시오.
