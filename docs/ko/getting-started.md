<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 시작하기

[Tiếng Việt](../getting-started.md) | [English](../en/getting-started.md) | [日本語](../ja/getting-started.md) | [简体中文](../zh/getting-started.md) | **한국어**

## `visup`으로 설치

Linux / macOS:

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
.\install.ps1
```

`visup`은 공식 릴리스를 다운로드하여 SHA-256으로 검증하고, `vis`와 `visup`을 설치하여
`PATH`에 넣습니다. Rust를 설치할 필요가 없습니다.
같은 한 줄 명령을 다시 실행하면 두 도구가 모두 업데이트됩니다.

## 첫 프로그램

`hello.vis`를 만드세요:

```vis
let name = "ViScript"
print("안녕하세요, {name}!")
```

실행하세요:

```sh
vis run hello.vis
```

출력: `안녕하세요, ViScript!`

## 일상적인 명령

```sh
vis check hello.vis   # 실행하지 않고 타입 검사
vis fmt hello.vis     # 포맷 결과를 stdout으로 출력(저장은 --write)
vis test              # 현재 프로젝트 테스트 실행
vis new myapp         # 새 프로젝트 스캐폴드
```

대화형 REPL(v2)은 여러 줄 블록을 받아들이고 식의 결과를 출력합니다:

```sh
vis repl
```

## 종료 코드

| 코드 | 의미 |
|---|---|
| 0 | 깔끔하게 실행됨 |
| 1 | `main`이 `Err`를 반환했거나, 검사 명령이 실패함 |
| 2 | 실행 전 문법/타입 오류, 잘못된 명령 사용, 또는 기능 거부(`VS0604`) |
| 3 | 샌드박스 커널을 강제할 수 없음(기능 거부는 `2`/`VS0604`) |
| 4 | `--sandbox-check`가 LSM 상태를 읽을 수 없음 |
| 101 | 런타임 트랩(`VS05xx`): `assert` 실패, 0으로 나누기, 범위 초과 인덱스, 예산 초과 |
| 130 | REPL에서 Ctrl-C |

참고: `fn main() -> int`가 `3`을 반환해도 종료 코드는 여전히 `0`입니다 — 반환된 정수는
종료 코드가 아닙니다. `main`에서 `Result::Err`를 반환할 때만 종료 코드 `1`이 나옵니다.

## 진단 언어

진단 메시지는 기본적으로 베트남어로 표시됩니다. `--lang ko`으로 전환하세요(`VIS_LANG=ko`도 가능하고,
`vis.toml`에 `[diagnostics] lang = "ko"`을 적는 방법도 있습니다):

```sh
vis run --lang ko hello.vis
vis explain VS0412   # 오류 코드 설명
```

## v0.8.0의 알려진 제한

- macOS 바이너리는 아직 Apple의 공증(notarization)을 받지 않았습니다. Gatekeeper가
  브라우저 다운로드를 차단하면,
  `xattr -d com.apple.quarantine <path-to-vis>`로 격리를 해제하세요.
- `ST-873`(`main`) 이후 Windows CSPRNG는 `ring::rand::SystemRandom`(`windows-csprng` 기능)을 사용합니다. 해당 기능이 없는 환경은 여전히 `VS0604` 트랩입니다.
- `visup update`는 설정된 채널(기본값 stable)을 따릅니다.
