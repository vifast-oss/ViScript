<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 표준 라이브러리 개요

[Tiếng Việt](../README.md) · [English](../en/stdlib-overview.md) · [日本語](../ja/stdlib-overview.md) · [简体中文](../zh/stdlib-overview.md) · **한국어**

`main`(공개 릴리스는 `v0.12.0`, 미출시 `0.13.0` 개발 중) 기준: 공개된 `v0.12.0` API는 **29개 모듈 461개 함수**이며, `main`은 이제 **34개 모듈 500개 함수**입니다. `v0.7.0`은 공개 API를 457개 함수/29개 모듈로 동결했으며, `v0.8.0`은 `proc.spawn_with`, `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes`를 추가하고 `path.is_abs`를 제거했습니다(`path.is_absolute` 사용). 전체 시그니처 목록은 저장소의 `agent/API-STD.txt`에 생성되며, 웹 [참조 페이지](https://viscript.vifast.org/ko/guide/reference)에서 필터와 함께 확인할 수 있습니다.

## `main`의 새 기능 (0.13.0 개발 중, 아직 미출시)

- **`std/text`**(4개 함수): `text.normalize(s, form)`은 전체 Unicode 정규화(NFC/NFD/NFKC/NFKD, 잘못된 형식은 `Err(Error)`)를 수행하고, `text.casefold(s)`는 전체 Unicode CaseFolding의 **근사** 구현(Unicode 소문자화에 `ß`/`ẞ` → `ss`, `ς` → `σ` 추가; `ﬁ`/`ﬀ` 같은 합자나 드문 호환 클래스는 병합하지 않음), `text.graphemes(s)`는 UAX #29의 **근사** 분할(결합 문자, 변형 선택자, 이모지 수정자/태그, ZWJ, 지역 표시자 국기 쌍, CRLF; HanGul jamo, Indic conjunct 재배열, 특수 keycap, GB9c 등은 표준보다 더 많은 클러스터로 나뉠 수 있는 알려진 제한), `text.word_count(s)`는 형태론 사전/단어 분리 규칙 없이 Unicode 공백으로 나눈 단어 수를 셉니다.
- **`std/compress`**(4개 함수): `compress.gzip_encode`/`gzip_decode`(RFC 1952; 디코딩은 `MultiGzDecoder`를 사용해 연결된 여러 gzip 멤버 허용)와 `compress.zlib_encode`/`zlib_decode`(RFC 1950)가 `bytes`를 다룹니다. zip 폭탄 방지를 위해 압축 해제 출력은 **64 MiB**(`COMPRESS_MAX_OUTPUT_BYTES`)로 제한되며, 손상된 데이터나 한도 초과는 panic 없이 `Err(Error)`를 반환합니다.
- **`std/coll`**(5개 함수): `coll.sorted_insert(xs, item)`, `coll.sorted_remove(xs, item)`, `coll.merge_sorted(a, b)`는 `Result[list[T], Error]`를 반환합니다(정렬되지 않은 목록, `NaN`, 비교 불가 값 또는 목록 상한 초과 ⇒ `Err(Error)`; `merge_sorted`는 안정적이며 같은 값은 `a`에서 먼저 취함). `coll.rotate_left(xs, n)`/`coll.rotate_right(xs, n)`은 `list[T]`를 반환합니다(길이로 나눈 나머지 회전, 음수 `n`은 반대 방향, 빈 목록 ⇒ `[]`, panic 없음).
- **`std/testing`**(6개 함수): `testing.assert_eq`, `assert_ne`, `assert_true`, `assert_false`, `assert_ok`, `assert_err`는 `Result[(), Error]`를 반환합니다(성공 ⇒ `Ok(())`, 실패 ⇒ 데이터 `Err(Error)`, **panic/trap 없음**; 메시지는 깊이·길이 상한으로 안전하게 압축 표시).
- **`std/shell`**(6개 순수 함수, 셸을 실행하지 않음): `shell.quote_posix`, `quote_windows`, `join_posix`, `join_windows`, `split_posix`, `split_windows`는 모두 `Result[..., Error]`를 반환하며 NUL ⇒ `Err`. POSIX 인용은 안전 문자 `[A-Za-z0-9_@%+=:,./-]`; Windows 인용은 `CommandLineToArgvW`/MSVCRT 규칙(`cmd.exe` 이스케이프가 아님). `split_posix`는 확장/명령 치환을 하지 않고 줄 계속/glob/`~`도 처리하지 않습니다. `split_windows`는 공백/탭만 분리합니다.
- **기존 모듈의 `main` 추가분**: `std/time`에 `parse_rfc3339`, `format_rfc3339`, `format_rfc3339_offset`, `add_ms`, `start_of_day`, `now_rfc3339` 추가(오프셋 필수 `Z`/`±HH:MM` 최대 ±23:59, 소수 초는 ms로 절단, 연도 `0000..=9999`; **IANA 시간대/DST는 아직 미지원**). `std/net`에 `udp_bind`, `udp_local_addr`, `udp_send_to`, `udp_recv_from`, `udp_close`, `resolve` 추가(UDP 핸들 `U<n>`, `max_bytes` 1..=65507, `timeout_ms = 0`은 블록, 비UTF-8 ⇒ `Err`; `cap[Net]`은 bind/send/resolve에 적용). `std/crypto`에 `blake3(str) -> str` 및 `blake3_bytes(list[int]) -> Result[str, Error]` 추가(32바이트 hex, 순수 Rust; keyed/derive/XOF/SIMD 미지원). `std/toml`은 RFC 3339 offset date-time을 정규화 문자열로 decode/encode(local date/time/local date-time 미지원).

- **`main`의 capability 강제와 플러그인 ABI**: 엄격 capability 모드(기본 `--strict-caps` 또는 프로그램이 어떤 cap이라도 선언한 경우)에서 `cap[Env]`/`cap[Term]`이 강제됩니다. `env.get`/`has`/`get_or`/`require`는 일치하는 `cap[Env]`(`@ "NAME"` 허용 목록 또는 맨 이름/`@ "*"`로 모든 변수)가 필요하고, `env.vars`는 허용된 항목만 반환하며, `std/term.*`와 `io.is_tty`/`io.read_line`/`io.read_stdin`은 `cap[Term]`이 필요합니다. 누락 시 변수 이름만 표시하고 `VS0604`로 trap합니다. `env.parse`, `io.eprint`/`eprintln`, `print`/stdout, `std/log`는 `cap[Term]`이 필요하지 않습니다. 플러그인 ABI는 `VIS_PLUGIN_ABI_V3 = 3`(V1/V2 호환; manifest v3 `timeout_ms`/`memory_max`/`fuel`; `fuel`은 파싱만 되고 런타임 강제는 아직 없음, `memory_max`는 정적 검사만, bytes streaming 미구현, WASI는 계속 `cap[Dir]`만 부여)입니다.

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
