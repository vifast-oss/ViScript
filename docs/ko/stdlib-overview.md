<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 표준 라이브러리 개요

[Tiếng Việt](../thu-vien-chuan.md) · [English](../en/stdlib-overview.md) · [日本語](../ja/stdlib-overview.md) · [简体中文](../zh/stdlib-overview.md) · **한국어**

`main`은 ST-975/VD-922 후 **29개 모듈의 461개 함수**입니다. 릴리스 `v0.7.0`은 공개 표준 라이브러리 API를 **29개 모듈의 457개 함수**로
동결했습니다(`std/bit`·`std/term` 추가, `fs.read_raw`/`write_raw`, `proc.run_out`/`run_with_out` + `ProcOut`, 스트리밍 I/O, Windows CSPRNG 포함. 이전 릴리스 `v0.6.0`은 27개 모듈 420개 함수). 전체 시그니처 목록은 저장소의 `agent/API-STD.txt`에 생성되며,
웹 [참조 페이지](https://viscript.vifast.org/ko/guide/reference)는
필터 상자와 함께 이를 렌더링합니다.

모듈들은 `std.*` 네임스페이스를 그룹화합니다: 인수, 컬렉션, 문자열,
숫자, 시간, IO, 파일 시스템, 네트워크, 프로세스, SQLite, JSON/TOML,
정규식, 암호화 도우미 등입니다. 실패할 수 있는 함수는
`Result[T, Error]`를 반환합니다.

## 내재 메서드

`Option`과 `Result`는 `map`, `and_then`,
`unwrap_or`, `ok_or`, `context`, … 등 20개 메서드의 공통 코어를 공유하므로,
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
