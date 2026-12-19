<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 표준 라이브러리 개요

[Tiếng Việt](../README.md) · [English](../en/stdlib-overview.md) · [日本語](../ja/stdlib-overview.md) · [简体中文](../zh/stdlib-overview.md) · **한국어**

`main`(`v0.12.0`) 기준(`v0.12.0`은 아키텍처/오류 모델/문서만 변경, API 동일): 표준 라이브러리 API는 **31개 모듈 469개 함수**입니다(`std/text` — Unicode 정규화/casefold/그래핌/단어 수, `std/compress` — gzip/zlib·압축 해제 상한 64 MiB 포함). `v0.7.0`은 공개 API를 457개 함수/29개 모듈로 동결했으며, `v0.8.0`은 `proc.spawn_with`, `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes`를 추가하고 `path.is_abs`를 제거했습니다(`path.is_absolute` 사용). 전체 시그니처 목록은 저장소의 `agent/API-STD.txt`에 생성되며, 웹 [참조 페이지](https://viscript.vifast.org/ko/guide/reference)에서 필터와 함께 확인할 수 있습니다.

모듈은 `std/...` 이름 공간으로 묶입니다: 인수, 컬렉션, 문자열,
숫자, 시간, IO, 파일 시스템, 네트워크, 프로세스, SQLite, JSON/TOML,
정규식, 암호화 도우미 등입니다. 실패할 수 있는 함수는
`Result[T, Error]`를 반환합니다.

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
