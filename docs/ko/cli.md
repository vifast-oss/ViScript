<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# CLI 참조

[Tiếng Việt](../cli.md) | [English](../en/cli.md) | [日本語](../ja/cli.md) | [简体中文](../zh/cli.md) | **한국어**

| 명령 | 목적 |
|---|---|
| `vis run <file.vis>` | VM에서 프로그램 실행(기본값. `--interp`로 HIR 인터프리터) |
| `vis run -e "<code>"` | 한 줄 프로그램 실행 |
| `vis check <file.vis>` | 실행하지 않고 타입 검사; `VSxxxx` 코드를 출력 |
| `vis test` | 프로젝트 테스트 실행(프로젝트에서는 `tests/`/`test/`, 저장소 루트에서는 `test/sem`) |
| `vis bench` | `bench fn` 마이크로 벤치마크 측정 |
| `vis fmt <file.vis>` | 포맷 결과를 stdout으로 출력(`--write`로 저장, `--check`는 확인만 수행) |
| `vis repl` | 대화형 REPL v2(여러 줄 블록, 식 결과) |
| `vis doc [path\|--std]` | 프로젝트 문서 생성(`--format md\|json\|html`, `--out`, `--module`, `--public-only`) |
| `vis explain VS0412` | 오류 코드 설명 |
| `vis new <name> [--template bin\|lib\|cli\|http\|etl]` | 새 프로젝트 스캐폴드(`vis.toml`, `src/`, `tests/smoke.vis`) |
| `vis init [--lib\|--bin]` | 현재 디렉터리에 `vis.toml` + `.gitignore` 초기화 |
| `vis add` / `remove` / `sync` / `update` | 패키지 관리(`vis.toml` + `vis.lock` v4, `$VIS_HOME/store/pkg`) |
| `vis pkg ...` | 패키지 관리 |
| `vis bundle ...` | 배포 가능한 번들 생성 |
| `vis lsp` | 언어 서버(VS Code 확장이 사용) |
| `vis watch ...` | 파일 변경 시 재실행 |

## 진단 언어

우선순위가 높은 순으로 동등한 세 가지 방법:

1. 명령줄의 `--lang vi|en|ja|zh|ko`
2. `VIS_LANG` 환경 변수
3. `vis.toml`의 `[diagnostics] lang = "en"`

잘못되었거나 없는 값은 베트남어(`vi`)로 폴백합니다.

## 기능 (Capabilities)

프로그램은 필요한 주변 기능(예를 들어 파일 또는
네트워크 접근)을 기능 헤더에 선언합니다. 네이티브 실행은 기본적으로
`--strict-caps`로 이를 강제하며, 거부된 작업은 `VS0604`로 실패하고
종료 코드 2가 됩니다. `--grant`는 한 번의 실행에 대해 특정 기능을 넓힙니다. 웹
플레이그라운드는 파일 시스템, 네트워크, 프로세스, SQLite 기능을 전혀
부여하지 않습니다 — 그 경계는 브라우저 호스트에 있으므로, 거기서는
이를 해제할 플래그가 없습니다.

## 종료 코드

`0` 정상 · `1` `main`의 `Err` 또는 실패한 검사 명령(`check`/`fmt --check`/`test`) ·
`2` 문법/타입/권한 오류 또는 잘못된 명령 사용 · `3` 샌드박스 커널을 강제할 수 없음 ·
`4` `--sandbox-check`가 LSM 상태를 읽을 수 없음 · `101` 런타임 트랩(`VS05xx`) · `130` REPL에서 Ctrl-C.
