<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript 시작 안내서

[Tiếng Việt](../../vi/guide/getting-started.md) · [English](../../en/guide/getting-started.md) · [日本語](../../ja/guide/getting-started.md) · [简体中文](../../zh/guide/getting-started.md) · **한국어**

## 1. 목적 및 범위

본 문서는 ViScript의 최소 설치 절차, 첫 번째 프로그램의 컴파일·실행 방법, 자주 사용하는 운영 명령, 그리고 시작 단계에서 유의해야 할 제한 사항을 제시합니다. 본 내용은 안정 릴리스 `v0.42.0`(2026-12-25; `v0.42.0` 태그만 붙이며 `1.0.0` 아님)에 적용됩니다.

## 2. 사전 요구 사항

- 운영체제: Linux, macOS 또는 Windows(PowerShell).
- 설치 프로그램 다운로드를 위한 네트워크 도구(Linux/macOS에서는 `curl`, Windows에서는 PowerShell).
- 바이너리 릴리스를 사용하는 경우 Rust 툴체인 설치는 필수 사항이 아닙니다.
- `visup` 기본 설치 디렉터리(Linux/macOS에서는 `~/.vis/`)에 대한 쓰기 권한.

## 3. 설치 절차

`visup` 설치 프로그램은 공식 릴리스를 다운로드하고, 필수 SHA-256 체크섬 검증을 수행한 뒤, `vis` 명령을 `PATH`에 배치합니다(`--no-modify-path`를 전달한 경우는 제외).

### 3.1. Linux 및 macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

설치 프로그램은 (i) `visup`을 설치하고, (ii) `stable` 채널의 최신 툴체인을 다운로드하며, (iii) 해당 버전을 기본값으로 설정합니다. 설치가 완료된 후 새 터미널 세션을 열어 `PATH`를 반영하십시오(설치 프로그램은 `$SHELL`에 따라 `~/.zshrc`, `~/.bashrc` 또는 `~/.profile`을 선택합니다). 또는 현재 세션에 환경 변수를 즉시 반영할 수 있습니다.

```sh
export PATH="$HOME/.vis/bin:$PATH"
```

설치 확인:

```sh
vis --version     # vis 0.42.0
visup --version   # visup 0.42.0
```

최신 버전으로 갱신하려면 위 설치 명령을 다시 실행하십시오(설치 프로그램이 `visup`과 툴체인을 함께 갱신합니다). 또는 다음 명령을 수행하십시오.

```sh
visup update stable
visup default stable
```

### 3.2. Windows (PowerShell)

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

PowerShell을 다시 열어 `PATH`를 반영한 뒤, `vis --version`으로 설치를 확인하십시오.

플랫폼 참고 사항: Windows에서 `crypto.random_bytes`/`random_token`/`uuid_v4` 함수는 `ring::rand::SystemRandom`(`windows-csprng` 기능)을 사용합니다. WASI 환경이거나 해당 기능이 활성화되지 않은 경우, 해당 호출은 `VS0604` 트랩을 발생시킵니다. WASI 런타임은 현재 Windows에서 평가되지 않았습니다.

> **macOS:** 릴리스는 위와 동일한 설치 절차를 사용하는 `arm64` 및 `x86_64` 자산을 제공합니다. 바이너리는 아직 Apple의 공식 코드 서명을 받지 않았습니다. 브라우저 다운로드 시 Gatekeeper가 실행을 차단하는 경우 `xattr -d com.apple.quarantine <vis-경로>`로 격리 속성을 제거하십시오. 오프라인 설치의 경우 플랫폼에 맞는 바이너리가 포함된 디렉터리를 지정하여 `--from-dir` / `-FromDir`를 사용하십시오.

## 4. 최소 프로그램

`hello.vis` 파일을 생성하십시오.

```vis
let name = "ViScript"
print("안녕하세요, {name}!")
```

실행:

```sh
vis run hello.vis
```

예상 출력:

```text
안녕하세요, ViScript!
```

### 4.1. 다른 언어에서 전환할 때 알아야 할 의미론적 특성

- **암묵적 `null`이 없음:** 값의 부재 가능성은 `T?` 타입으로 표현하며, `Some`/`None`을 통해 명시적으로 처리합니다.
- **데이터/행위 모델:** 데이터는 `type`으로 선언하고, 행위는 `impl`을 통해 부여합니다. 클래스와 상속은 사용하지 않습니다.
- **동시성:** `spawn`/`await`를 `chan` 채널과 함께 사용합니다.
- **유니코드 식별자:** 변수 및 함수 이름에 한글 등 유니코드 문자를 사용할 수 있습니다.
- **모듈 이름 공간:** 표준 라이브러리 모듈은 `std/*` 형식을 사용합니다(예: `use std/str`). 이전 점 표기(`std.str`)는 사용하지 않습니다.

상호작용형 예제와 과제별 학습 자료는 투어(<https://viscript.vifast.org/guide/tour>)에서 확인할 수 있습니다.

### 4.2. 빠른 실험

- REPL(파일 생성 불필요): `vis repl` (`:type <식>`으로 타입 확인, `:quit`으로 종료).
- 브라우저 플레이그라운드: `bin/vis-web-build --apply`로 패키징한 뒤 `web/dist/`를 여십시오(공개 배포: <https://viscript.vifast.org/>).

저장소를 복제한 경우, 함께 제공되는 예제를 실행할 수 있습니다.

```sh
vis run web/server/static/content/examples/xin-chao.vis   # Xin chào, ViScript!
vis run web/server/static/content/examples/ham.vis        # Chào Minh, hẹn gặp lại! + 49
```

## 5. 자주 사용하는 운영 명령

| 명령 | 기능 |
|---|---|
| `vis run <파일.vis>` | 프로그램을 컴파일하고 실행합니다. |
| `vis check <파일…>` | 구문 및 정적 타입을 검사하며, 실행하지 않습니다. |
| `vis fmt <파일>` | 표준 형식화 결과를 출력합니다(`--write`로 덮어쓰기, `--check`로 검사). |
| `vis test` | 현재 디렉터리/프로젝트의 테스트를 실행합니다. |
| `vis watch <check\|run\|test> <파일…>` | 파일/디렉터리 변경 시 자동으로 다시 실행합니다(CI에서는 `--once`). |
| `vis bundle <파일.vis> -o <출력.visb>` | 여러 파일을 배포용 단일 `.visb`로 묶습니다. |
| `vis new <디렉터리>` | 샘플 프로젝트를 초기화합니다(`vis.toml`, `src/`, `tests/smoke.vis`). |
| `vis init [--lib\|--bin]` | 기존 디렉터리에 `vis.toml`과 `.gitignore`를 초기화합니다. |
| `vis doc <경로\|--std>` | `##` 주석으로부터 문서를 생성하거나 `std/<module>` 함수를 조회합니다(`use std/<module>` + `<module>.<fn>`). |
| `vis explain <VSxxxx>` | 진단 코드를 설명합니다. |
| `vis --help` | 도움말을 표시합니다(stdout, 종료 코드 0). |

## 6. 종료 코드 규약

| 코드 | 운영상 의미 |
|---:|---|
| `0` | 정상적으로 완료되었습니다. |
| `1` | 진단 오류(check/compiler), `main`이 `Result.Err`를 반환, 테스트 실패, 또는 `fmt --check`가 형식화 필요를 감지한 경우. |
| `2` | CLI 사용 오류(`run` 시 구문/타입 오류 포함) 또는 기능 거부(`VS0604`). |
| `3` | 커널 샌드박스를 강제할 수 없는 경우(기능 거부는 `2`/`VS0604`). |
| `4` | `--sandbox-check`가 LSM 상태를 읽을 수 없는 경우. |
| `101` | 런타임 트랩(예: `assert` 실패, 0으로 나누기). |
| `130` | REPL에서 사용자가 Ctrl-C로 중단한 경우. |

참고: `fn main() -> int`가 `3`을 반환하더라도 프로세스 종료 코드는 여전히 `0`입니다. 반환된 정수는 프로세스 종료 코드로 해석되지 않습니다. `main`에서 `Result.Err`를 반환하는 경우에만 종료 코드 `1`이 발생합니다. 특정 종료 코드로 종료해야 하는 경우에는 `std/proc` 모듈의 `proc.exit(code)`를 사용하십시오.

## 7. 알려진 제한 사항(유의 사항)

- **엄격 권한 모드(strict-caps):** 프로그램은 `cap`으로 선언된 범위 내에서만 읽기/쓰기/네트워크 로드를 수행할 수 있습니다. 임의의 파일로 빠르게 실험할 때는 일시적으로 `vis run --no-strict-caps <파일>`을 사용할 수 있습니다. `use pkg/...`를 사용하는 프로그램에서는 경고가 발생합니다.
- **문장 단위 구문 복구:** 파서는 한 번의 실행에서 여러 독립 오류를 보고할 수 있으므로, 보고된 순서에 따라 수정하는 것을 권장합니다.
- **`"..."` 문자열 내부의 JSON:** `{` 문자는 보간(interpolation)의 시작으로, `:`는 형식 지정자(format spec)로 해석될 수 있습니다. 따라서 `"{\"a\":1}"` 표현식은 `VS0412`를 유발할 수 있습니다. 원시 문자열 `r"""{"a":1}"""` 또는 중괄호 이스케이프 `"{{\"a\":1}}"` 사용을 권장합니다.
- **실수(`float`) 비교:** `0.1 + 0.2 == 0.3`의 결과는 `false`입니다. 오차 허용 비교(`math.abs(a - b) < 1e-6`)를 사용하십시오. `NaN == NaN` 역시 `false`입니다.
- **정수(`int`) 오버플로:** `vis check`는 통과하더라도 실행 시 오버플로가 `VS0507` 트랩(종료 코드 `101`)을 발생시킬 수 있습니다. 연산 전에 범위를 점검해야 합니다.
- **`int | str` 형태의 유니언 타입 미지원:** `enum`/`dyn Trait`를 사용하거나 함수를 분리하십시오([`../han-che-ngon-ngu.md`](../../vi/han-che-ngon-ngu.md) 참조).
- **`for` 순회의 범위:** `list`/`set`/`map`/`str`/`range`/`stream`(및 tuple)만 순회할 수 있습니다. `for i in n` 형태는 `VS0412`를 보고하므로 `for i in 0..n:`을 사용하십시오.
- **macOS:** 3.1절/3.2절의 참고 사항을 참조하십시오.

## 8. 다음 참고 문서

- 실행 가능한 예제: [`../../web/server/static/content/examples/`](../../../web/server/static/content/examples/) (과제별 목차: [`../../web/server/static/content/examples/README.md`](../../../web/server/static/content/examples/README.md)).
- 표준 라이브러리 개요: [`stdlib-overview.md`](../stdlib-overview.md).
- CLI 명령 참조: [`cli.md`](../cli.md).
- 오류 처리: [`../xu-ly-loi.md`](../../vi/xu-ly-loi.md).
- JSON 처리: [`../xu-ly-json.md`](../../vi/xu-ly-json.md).
- 파일 및 경로 처리: [`../xu-ly-tep.md`](../../vi/xu-ly-tep.md).
- 수준별 학습 경로: [`../xu-ly-lo-trinh.md`](../../vi/xu-ly-lo-trinh.md).
- 엔드 투 엔드 샘플 프로젝트(CLI CSV→JSON): [`../xu-ly-du-an-mau.md`](../../vi/xu-ly-du-an-mau.md).
- 오류 코드 조회: [`../xu-ly-loi-thuong-gap.md`](../../vi/xu-ly-loi-thuong-gap.md).
- 치트 시트: [`../xu-ly-cheat-sheet.md`](../../vi/xu-ly-cheat-sheet.md).

HTTP, SQLite, 정규식, 비동기, 보안, Python/JS/Rust에서의 전환 등 기타 주제별 안내서는 [`README.md`](../README.md) 목차에 정리되어 있습니다.
