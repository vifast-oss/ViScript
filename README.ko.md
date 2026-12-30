<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
<p align="center">
  <img src="resources/brand/viscript-icon.svg" alt="ViScript" width="104" height="104">
</p>

<p align="center">
  🇻🇳 <a href="README.md">Tiếng Việt</a> · 🇬🇧 <a href="README.en.md">English</a> · 🇯🇵 <a href="README.ja.md">日本語</a> · 🇨🇳 <a href="README.zh.md">简体中文</a> · 🇰🇷 <strong>한국어</strong>
</p>

# ViScript

**현대적이고 안전하며 즉시 사용할 수 있는 프로그래밍 언어입니다. Python과 같이 간결한 문법, Rust와 같은 정적 타입 검사, 그리고 베트남어 식별자 및 오류 진단을 지원합니다.**

버전: **`0.91.0`** (현재 공개 릴리스, 2026-12-30) · 이전 버전 <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.90.0" target="_blank" rel="noopener noreferrer"><code>v0.90.0</code></a> · 포인터 없음, `unsafe` 없음, 클래스 상속 없음 · `vis run` 단일 명령으로 실행합니다.

웹에서 바로 체험하십시오(플레이그라운드, REPL, 미니 게임, 23개 레슨 튜토리얼): <a href="https://viscript.vifast.org/" target="_blank" rel="noopener noreferrer">https://viscript.vifast.org/</a> · 최신 릴리스는 <a href="https://github.com/vifast-oss/ViScript/releases/latest" target="_blank" rel="noopener noreferrer">GitHub Releases</a>에서 다운로드하십시오.

---

## 1. 설치

가장 빠른 방법은 버전 관리자 **`visup`**을 설치하는 것입니다. `visup`은 공식 릴리스를 자동으로 내려받고, 필수 SHA-256 검증을 수행한 뒤 `vis` 명령을 설치합니다(Rust 설치나 직접 컴파일이 필요하지 않습니다).

### Linux 및 macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

설치 프로그램은 `visup`을 설치하고, stable 채널의 최신 툴체인을 내려받아 기본값으로 설정합니다.
새 `PATH`를 반영하려면 새 터미널을 여십시오(설치 프로그램은 `$SHELL`에 따라 프로필 파일을 자동으로 선택합니다: zsh는 `~/.zshrc`, bash는 `~/.bashrc`/`~/.profile`이며, 필요한 로드 명령을 함께 출력합니다). 또는 현재 터미널에서 `export PATH="$HOME/.vis/bin:$PATH"`를 추가하십시오. 동일한 한 줄 명령을 다시 실행하면 `visup`과 툴체인을 모두 갱신합니다(`visup self update` + `visup update stable`).

### Windows (PowerShell)

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

*(설치 후 PowerShell을 다시 열어 새 `PATH`를 반영하거나, `$env:USERPROFILE\.vis\bin`을 `PATH`에 추가하십시오. 갱신하려면 위 두 줄을 다시 실행하십시오.)*

> **ViScript를 처음 사용하십니까?** [빠른 시작](docs/ko/guide/getting-started.md)을 읽어 주십시오. 설치부터 첫 프로그램 실행까지 5분이면 충분하며, 반드시 알아야 할 종료 코드 표와 실제 제한 사항도 함께 설명합니다.

### 설치 후 확인

```sh
vis --version     # vis 0.91.0
visup --version   # visup 0.91.0 (+net-sig) (+embedded-key 6b8cd006…)
```

### VS Code 확장(선택 사항)

<a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.91.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.91.0</code></a>에서 `viscript-0.91.0.vsix` 파일을 내려받아 설치하면, 구문 강조, 자동 완성(`.` 입력 이후 포함), 정의로 이동, `vis lsp` 기반의 즉시 오류 진단 기능을 사용할 수 있습니다.

```sh
code --install-extension viscript-0.91.0.vsix
```

> **오프라인 설치 또는 바이너리 직접 다운로드:** <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.91.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.91.0</code></a>의 릴리스 자산, [`docs/VISUP.md`](docs/VISUP.md) 안내, 또는 [소스에서 빌드](#소스에서-빌드)를 참조하십시오. macOS 바이너리는 아직 Apple의 공식 코드 서명을 받지 않았습니다. 브라우저 다운로드 후 Gatekeeper가 차단하는 경우 `xattr -d com.apple.quarantine <vis-경로>`로 격리 속성을 제거하십시오.

---

## 2. 60초 안에 바로 사용하기

### 방법 1 - `.vis` 파일을 바로 실행

`hello.vis` 파일을 생성하십시오.

```python title="ViScript"
let name = "ViScript"
print("안녕하세요, {name}!")
```

실행:

```sh
vis run hello.vis
```

```text
안녕하세요, ViScript!
```

### 방법 2 - REPL에서 바로 시도

```sh
vis repl
```

식을 입력하면 즉시 실행됩니다. `:type <식>`으로 타입을 확인하고, `:help`로 명령 목록을 확인하며, `:quit`으로 종료하십시오.

**설치 없이 브라우저에서 체험:** `bin/vis-web-build --apply`로 플레이그라운드를 빌드한 뒤 브라우저에서 `web/dist/`를 여십시오(플레이그라운드는 브라우저 탭 안에서 WASM으로 실행되며, [`web/server/static/examples.json`](web/server/static/examples.json)에 포함된 예제를 제공합니다).

### 방법 3 - 완전한 프로젝트 생성

```sh
vis new my-app
cd my-app
vis run               # 프로그램 실행 (vis.toml의 entry `src/main.vis`)
vis check             # 실행 없이 구문 및 타입 검사
vis test              # 테스트 스위트 실행 (tests/smoke.vis)
vis bench             # bench fn 벤치마크 실행
vis fmt --write .     # 소스 코드 서식 정규화
```

---
## 3. 일상적인 사용 안내

### 명령줄 인수 전달

프로그램 인수는 `--` 뒤에 두고, `main(args: list[str])`로 받습니다.

```python title="ViScript"
fn main(args: list[str]):
    let name = args.get(0) ?? "친구"
    print("안녕하세요, {name}!")
```

```sh
vis run hello.vis -- 민준
vis hello.vis -- 민준            # 자동 라우팅: `vis run hello.vis -- 민준`와 동일
```

### 코드 조각 빠르게 실행

`vis run -e '<코드>'`는 인라인 소스를 실행합니다. 파일을 생성할 필요가 없으며, 바이트코드 캐시도 사용하지 않습니다.

```sh
vis run -e 'print("안녕하세요, ViScript!")'
vis run --interp -e 'print(1 + 2)'   # HIR 인터프리터 엔진(참조/디버그)
```

스크립트 첫 줄의 `#!...`는 `#` 주석과 동일하게 무시되므로 shebang을 사용할 수 있습니다.

```python title="ViScript"
#!/usr/bin/env vis
fn main():
    print("직접 실행")
```

```sh
chmod +x hello.vis
./hello.vis
```

### 바이트코드 VM(기본값)과 `--interp`

기본적으로 `vis run`/`vis test`/`vis bench`는 **바이트코드 가상 머신(VM)** 에서 실행됩니다(인터프리터 엔진보다 4–19배 빠르며, 다음 실행을 위해 바이트코드 캐시를 자동으로 저장합니다). HIR 인터프리터(참조/디버그 엔진)로 실행하려면 `--interp`를 추가하십시오. 레거시 `--vm` 플래그는 제거되었으며(알 수 없는 플래그로 거부, 종료 코드 2), 더 이상 사용하지 않습니다.

```sh
vis run hello.vis
vis run --interp hello.vis   # 참조 엔진(더 느림)
```

### `cap[...]` 권한으로 안전하게 파일 읽기/쓰기

`v0.1.0`부터 ViScript는 **기본 권한 보호(`--strict-caps`)를 활성화**합니다. 프로그램은 `main`에 `cap[...]` 권한을 선언하지 않으면 파일을 임의로 읽거나 쓰거나 네트워크를 호출할 수 없습니다.

```python title="ViScript"
use std/fs

fn main(data: cap[Dir] @ p"./data") -> Result[(), Error]:
    let content = fs.read("./data/notes.txt")?
    print(content)
    Ok(())
```

`./data/notes.txt`가 존재할 때 실행하거나, `--grant`로 `data` 권한의 루트를 확장하십시오(아래 예시는 코드의 `./data/...` 경로가 cap 범위 안에 포함되도록 `.`를 부여합니다).

```sh
vis run read.vis
vis run read.vis --grant data=.
```

- 실행 전에 프로그램이 요구하는 권한을 확인하려면: `vis run --dry read.vis`.
- 빠른 실험 스크립트에서 권한 검사를 일시적으로 비활성화하려면 `--no-strict-caps`를 추가하십시오(경고만 출력하려면 `--audit-caps`).
- `v0.13.0`에서는 `cap[Env]`/`cap[Term]`도 강제됩니다: `env.get/has/get_or/require`는 `cap[Env] @ "NAME"`(또는 맨 이름/`@ "*"`)이 필요하고, `env.vars`는 허용 목록으로 필터링되며, `std/term.*`와 `io.is_tty`/`read_line`/`read_stdin`은 `cap[Term]`이 필요합니다. 누락 시 `VS0604`로 trap합니다(변수 이름만 표시).
- Linux에서는 `--sandbox`를 추가하여 Linux 커널 Landlock 기반 파일 시스템 격리 계층을 활성화할 수 있습니다.

### 오류를 즉시 이해하고 수정하기

모든 컴파일 오류 및 런타임 오류에는 명확한 `VSxxxx` 코드가 부여됩니다.

```text
prog.vis:3:7: error VS0414: 연산자 `+`: `str`과(와) `int`의 타입/단위가 일치하지 않습니다
```

상세 설명은 다음 명령으로 조회할 수 있습니다(베트남어, 영어, 일본어, 중국어, 한국어 5개 언어 지원).

```sh
vis explain VS0412
vis explain --lang en VS0412
vis explain --list
```

### 패키지 관리(`vis add`, `vis pkg`) 및 버전 관리(`visup`)

```sh
vis add <name>[@<req>]          # vis.toml + vis.lock에 추가하고 저장소로 가져오기
vis add github:user/repo@v0.2.0 # GitHub에서 직접 추가(레지스트리 불필요)
vis remove <name>               # 패키지 제거 및 vis.lock 갱신
vis sync                        # vis.toml + vis.lock을 $VIS_HOME/store로 동기화
vis update                      # 기존 제약 범위 내에서 갱신
vis pkg vendor                  # 오프라인용으로 ./vendor에 복사
vis pkg verify                  # manifest/tree 무결성(및 서명, 있는 경우) 검증
vis pkg pack | publish | keygen # 패키징, Sparse Index 게시, 키 생성

visup install stable            # visup-channel2 채널에서 툴체인 설치
visup check                     # 채널의 최신 버전 확인
visup update                    # 갱신(이미 최신이면 멱등)
visup self update               # visup 자체 갱신
visup doctor                    # VIS_HOME/툴체인/shim 진단
visup show                      # 현재 사용 중인 vis 버전 표시
```

`visup` 데이터는 단일 `$VIS_HOME`(기본값 `~/.vis`)에 저장됩니다. 프로젝트별 툴체인은 `vis.toml`의 `[toolchain] vis = "..."`로 고정할 수 있습니다. 자세한 내용은 [`docs/VISUP.md`](docs/VISUP.md)를 참조하십시오.

보안/릴리스 참고(F3/F4/F5): `visup` 채널 manifest는 Ed25519 서명을 fail-closed로 검증합니다. `visup self update --from-file/--url`은 명시적 키가 있을 때 `.sig`를 요구하며, 내장 키만 있는 경우에는 명시적 `--sha256` 앵커를 요구합니다(F3). 릴리스 자산 스크립트는 `bin/vis-release-assets --require-sign --sign` 플래그를 지원하며, 서명 ceremony가 요구될 때 미서명 상태를 fail-closed로 차단합니다(F4, `--require-sign`은 릴리스 자산 스크립트 플래그이며 `visup` 플래그가 아닙니다). 또한 `visup update`/`visup self update`는 기본적으로 다운그레이드를 차단하며, 의도적인 다운그레이드가 필요한 경우에만 `--allow-downgrade`를 명시적으로 지정해야 합니다(F5).

### 자주 사용하는 명령 요약

| 명령 | 용도 |
|---|---|
| `vis run [플래그] <파일.vis> [-- 인수…]` | 프로그램 실행(기본 **VM**; `-e <코드>`, `--interp`, `--stdin`, `--time`, `--grant`, `--dry`, `--sandbox`, `--workers N`) |
| `vis <파일.vis\|.vish\|.visb> [-- 인수…]` | `vis run`처럼 자동 라우팅 |
| `vis check [--stdin] [--json] <파일…>` | 실행하지 않고 구문 및 타입 검사 |
| `vis test [--interp] [--filter <이름>] [경로]` | `test fn` 함수 및 픽스처 실행(기본 **VM**) |
| `vis bench [--interp] [--filter <이름>] [--list] [--json] [경로]` | `bench fn` 마이크로 벤치마크 측정(기본 **VM**, 프로세스 내 측정) |
| `vis add <spec> … \| vis remove <이름> \| vis sync \| vis update` | 패키지 추가/제거/동기화/갱신(`vis.toml` + `vis.lock` v4) |
| `vis fmt [--write\|--check [--diff\|--stat\|--json\|--list]] <파일\|디렉터리>` | 소스 코드 서식 정리(`--normalize-space`, `--normalize-use` 지원) |
| `vis new <디렉터리> [--template bin\|lib\|http\|cli\|etl]` | 샘플 프로젝트 구조를 빠르게 생성(`vis.toml`, `.gitignore`, `src/`, `tests/smoke.vis` 포함) |
| `vis init [--lib\|--bin]` | 기존 디렉터리에 `vis.toml` + `.gitignore` 초기화(소스 코드는 덮어쓰지 않음) |
| `vis watch [--once] <check\|run\|test> <파일> [-- 인수…]` | 파일 변경 시 자동 재실행(폴링, 디바운스) |
| `vis bundle <파일.vis> [-o out.visb] [--force]` | 전체 모듈 그래프를 하나의 `.visb` 파일로 패키징 |
| `vis repl` | 한 줄씩 대화형으로 실행하는 REPL 환경 열기 |
| `vis explain [--lang vi\|en\|ja\|zh\|ko\|all] <VSxxxx>` | 오류 코드 상세 설명(5개 언어) |
| `vis doc <경로\|--std> [--format md\|json\|html] [--out <디렉터리>] [--module <이름>] [--public-only]` | `##` 주석에서 Markdown/JSON/HTML 문서 생성 또는 `std.*` 조회 |
| `vis pkg <명령>` | 레지스트리 게시 및 관리(`pack`, `publish`, `vendor`, `list`, `tree`, `outdated`, `verify`, `keygen`, `gc`) |
| `vis cache [--path\|--clear]` | 바이트코드 캐시 조회 또는 삭제 |
| `vis version [--json]` | `vis`/툴체인 버전 출력(CI용 JSON 지원) |
| `vis plugin check\|run <plugin.wasm>` | WASI 플러그인 검사/실행 |
| `vis lsp --stdio` | 편집기용 Language Server 시작 |
| `vis doctor [--json]` | 환경 정보와 빌드 기능 점검 |

---
## 4. 5분 만에 문법 익히기

아래의 모든 코드는 완전한 ViScript 프로그램입니다(`test/readme-examples.py`로 자동 검증됩니다). `.vis` 파일에 복사한 뒤 `vis run`으로 실행하십시오.

### 변수(`let`, `var`), 함수, 조건문

```python title="ViScript"
let name = "민준"     # let: 불변(재할당 불가)
var age = 17          # var: 변경 가능
age += 1

fn grade(score: float) -> str:
    if score >= 8.0:
        "우수"
    elif score >= 6.5:
        "양호"
    else:
        "더 노력"

print("안녕하세요 {name} ({age}세) - {grade(8.5)}")
```

```text
안녕하세요 민준 (18세) - 우수
```

> 함수 본문의 마지막 줄은 자동으로 반환값이 됩니다(`return`이 필요하지 않습니다). 들여쓰기는 공백 4칸을 사용합니다.

### 반복문, 리스트, 집합 `set`, `map`, `stream`

```python title="ViScript"
for i in 0..3:
    print("라운드 {i}")

let xs = [1, 2, 3, 4]
print(xs.map(x => x * 2))
print(xs.filter(x => x > 2).sum())

let seen = set{1, 2, 2, 3}
print(seen.len(), seen.has(2))

let scores = {"민준": 8.5, "서연": 7.0}
print(scores["민준"], scores.keys())

# stream[T]: 지연 풀 처리(중간 리스트를 생성하지 않음)
let result = xs.stream().filter(x => x % 2 == 0).map(x => x * 10).collect()
print(result)
```

```text
라운드 0
라운드 1
라운드 2
[2, 4, 6, 8]
7
3 true
8.5 [민준, 서연]
[20, 40]
```

> `0..3`은 `0, 1, 2`를 의미합니다. `3`까지 포함하려면 `0..=3`으로 작성하십시오.

### 레코드(`type`), `enum`, `match`, `trait` / `dyn Trait`

```python title="ViScript"
type Student:
    name: str
    score: float = 0.0

enum Shape:
    Circle(r: float)
    Square(side: float)

fn area(s: Shape) -> float:
    match s:
        Shape.Circle(r): 3.14 * r * r
        Shape.Square(c): c * c

trait Describe:
    fn describe(self) -> str

impl Describe for Student:
    fn describe(self) -> str:
        "{self.name}: {self.score}"

let s1 = Student(name: "민준", score: 8.5)
let s2 = s1 with score: 9.0
let group: list[dyn Describe] = [s1, s2]
for x in group:
    print(x.describe())
print(area(Shape.Circle(2.0)))
```

```text
민준: 8.5
민준: 9
12.56
```

> `class`나 상속은 없습니다. `with`는 기존 레코드를 수정하지 않고 새 레코드를 생성합니다. `match`는 모든 분기를 빠짐없이 다루어야 합니다.

### 값이 없을 수 있는 타입(`T?`)과 오류 처리(`Result`)

```python title="ViScript"
fn divide(a: int, b: int) -> Result[int, str]:
    if b == 0:
        return Err("0으로 나누기")
    Ok(a // b)

fn main():
    let xs = [10, 20, 30]
    let o = xs.get(1)            # Some(20)
    if let Some(v) = o:
        print("{v} 있음")
    print(xs[9]? ?? -1)          # 안전한 인덱싱은 T?를 반환하며, 기본값은 -1

    print(divide(10, 2))
    print(divide(10, 0))

    let r = divide(10, 0)
    let result = r else err:
        print("오류: {err}")
        return
    print(result)
```

```text
20 있음
-1
Ok(5)
Err(0으로 나누기)
오류: 0으로 나누기
```

> `/`는 항상 `float`를 반환합니다(`7 / 2 == 3.5`). 정수 몫 나눗셈에는 `//`를 사용합니다(`7 // 2 == 3`). 숫자 변환에는 `int(x)` / `float(x)`를, 문자열 파싱에는 `str.parse_int` / `str.parse_float`를 사용하십시오.

### 내장 측정 단위와 JSON

```python title="ViScript"
use std/json

type Loan:
    name: str
    amount: int

print(1kb + 1kib)     # 크기: 단위가 맞지 않는 덧셈(예: 1kb + 1h)은 컴파일 오류
print(2h + 30m)       # 시간

let k = Loan(name: "책", amount: 80000)
let text = json.encode(k) else err:
    print("인코딩 오류: {err}")
    return
print(text)
print(json.decode(text))
```

```text
2.02kb
2h30m
{"name":"책","amount":80000}
Ok(Obj({"name": Str(책), "amount": Num(80000)}))
```

### `async`, `spawn`, 채널 `chan`을 이용한 동시성

```python title="ViScript"
async fn put(ch: Chan[int], v: int) -> ():
    let _ = ch.send(v)

fn main():
    let ch = chan[int](0)       # 랑데부 채널(버퍼 없음)
    let w = spawn put(ch, 42)
    let got = ch.recv() ?? 0
    let _ = await w
    print(got)
```

```text
42
```

### 파일 안에 테스트 작성

```python title="ViScript"
fn add(a: int, b: int) -> int:
    a + b

test fn add_positive():
    assert add(1, 2) == 3

test fn add_negative():
    assert add(-1, -2) == -3
```

`vis test add.vis` 실행 결과:

```text
TAP version 13
1..2
ok 1 - add_positive
ok 2 - add_negative
```

### 초보자가 자주 혼동하는 사항

| 혼동하기 쉬운 점 | ViScript에서의 올바른 방법 |
|---|---|
| `let` 변수 재할당 | `let`은 불변입니다. 값을 변경하려면 `var`를 사용하십시오 |
| `1 < x < 10` | `1 < x and x < 10`처럼 명시적으로 작성하십시오 |
| `7 / 2`가 정수라고 기대함 | `/`는 항상 `float`(`3.5`)를 반환합니다. 정수 몫은 `//`(`3`)를 사용하십시오 |
| 범위를 벗어난 `xs[9]` | trap 대신 `T?`를 반환하는 `xs[9]?` 또는 `xs.get(9)`를 사용하십시오 |
| `match` 분기 누락 | 모든 분기를 열거하거나 `_`를 추가해야 합니다 |
| 파일 접근 시 `VS0604` 발생 | `--strict-caps`가 기본 활성화되어 있습니다. `main`에 `cap[Dir]`를 선언하거나, 빠른 실험 시에는 `--no-strict-caps`를 사용하십시오 |

### 빠른 참조: ViScript ↔ Python ↔ Rust

| 작업 | ViScript | Python | Rust |
|---|---|---|---|
| 불변 / 가변 변수 | `let x = 1` / `var x = 1` | `x = 1` | `let x = 1;` / `let mut x = 1;` |
| 함수 | `fn f(x: int) -> int:` | `def f(x):` | `fn f(x: i64) -> i64 { }` |
| 조건문 | `if` / `elif` / `else:` | 동일 | `if` / `else if` / `else` |
| 반복문 | `for i in 0..3:` | `for i in range(3):` | `for i in 0..3 { }` |
| 컬렉션 | `[1, 2]` / `set{1, 2}` / `{"a": 1}` | `[1, 2]` / `{1, 2}` / `{"a": 1}` | `vec![]` / `HashSet` / `HashMap` |
| 데이터 타입 | `type U:` / `enum S:` | `@dataclass` / `Enum` | `struct U` / `enum S` |
| 값 없음과 오류 | `int?`, `None`, `??` / `Result[T, E]`, `?` | `int \| None` / `try/except` | `Option<i64>` / `Result<T, E>` |
| 문자열 포맷 | `"안녕하세요 {name}, {x:.2}"` | `f"안녕하세요 {name}, {x:.2f}"` | `format!("안녕하세요 {name}, {x:.2}")` |

---
## 5. 지원 플랫폼 및 표준 라이브러리

| 플랫폼 | 지원 수준 (`v0.45.0`) |
|---|---|
| **Linux `x86_64`** | **Tier 1** - `.tar.gz` 패키지, `visup`, Landlock `--sandbox` |
| **Windows `x86_64`** | **Tier 1** - `.zip` 패키지, `visup.exe`(Landlock 없음, `FsGuard` 경로 기반 권한 검사). `v0.7.0`부터 `crypto.*` CSPRNG는 `ring::rand::SystemRandom`을 사용합니다(`windows-csprng` 기능; 이전 버전은 `VS0604` trap) |
| **macOS `arm64` 및 `x86_64`** | **Tier 1** - `.tar.gz` 패키지, `visup`(Landlock 없음; `x86_64` 빌드는 Rosetta로 스모크 테스트됨) |
| **WASI (`wasm32-wasip1`)** | preopen 범위가 제한된 러너(`vis-host-wasm`) |

**표준 라이브러리 (`API-STD = 685`, `v0.91.0`은 36개 모듈 685개 함수(API 변경 없음); 역사 `v0.90.0`: 665/35; `v0.89.0`은 665/35, `v0.88.0`은 665/35, `v0.87.0`은 665/35, `v0.86.0`은 665/35, `v0.85.0`은 665/35, `v0.84.0`은 665/35, `v0.83.0`은 665/35, `v0.82.0`은 665/35, `v0.81.0`은 665/35, `v0.80.0`은 665/35, `v0.79.0`은 665/35, `v0.78.0`은 665/35, `v0.77.0`은 665/35, `v0.76.0`은 665/35, `v0.75.0`은 665/35, `v0.74.0`은 665/35, `v0.73.0`은 665/35, `v0.72.0`은 665/35, `v0.71.0`은 665/35, `v0.70.0`은 665/35, `v0.69.0`은 665/35, `v0.68.0`은 665/35, `v0.67.0`은 665/35, `v0.66.0`은 665/35, `v0.65.0`은 665/35, `v0.64.0`은 665/35, `v0.63.0`은 665/35, `v0.62.0`은 665/35, `v0.61.0`은 665/35, `v0.60.0`은 665/35, `v0.59.0`은 665/35, `v0.58.0`은 665/35, `v0.57.0`은 665/35, `v0.56.0`은 665/35, `v0.55.0`은 665/35, `v0.54.0`은 665/35, `v0.53.0`은 665/35, `v0.52.0`은 665/35, `v0.51.0`은 665/35, `v0.50.0`은 665/35, `v0.49.0`은 665/35, `v0.48.0`은 665/35, `v0.43.0`은 665/35, `v0.42.0`은 663/35, `v0.41.0`은 661/35, `v0.40.0`은 657/35, `v0.39.0`은 654/35, `v0.38.0`은 648/35, `v0.37.0`은 643/35, `v0.36.0`은 642/35, `v0.35.0`은 641/35, `v0.34.0`은 640/35, `v0.33.0`은 639/35, `v0.32.0`은 637/35, `v0.31.0`은 635/35, `v0.30.0`은 632/35, `v0.29.0`은 630/35, `v0.28.0`은 627/35, `v0.27.0`은 624/35, `v0.26.0`은 621/35, `v0.25.0`은 618/35, `v0.24.0`은 615/35, `v0.23.0`은 612/35, `v0.22.0`은 610/35, `v0.21.0`은 608/35, `v0.20.0`은 605/35, `v0.19.0`은 603/35, `v0.18.0`은 601/35, `v0.17.0`은 599/35, `v0.16.0`은 597/35, `v0.15.0`은 594/35, `v0.14.0`은 `565/34`, `v0.13.0`은 `502/34`, `v0.12.0`은 `461/29`)** — `vis doc --std` 또는 [`docs/ko/stdlib-overview.md`](docs/ko/stdlib-overview.md)를 참조하십시오.

| 모듈 | 주요 기능 |
|---|---|
| `std/fs` | 파일 읽기/쓰기, `read_json`/`write_json`/`write_lines`, `remove_dir`/`remove_all`, `copy_all`/`replace`, `read_raw`/`write_raw`(`bytes`), `read_lines_stream`, `temp_dir`/`temp_file` |
| `std/path` | join/normalize/parts, `is_absolute`/`extension`/`file_name` |
| `std/str` | 검색/분할/치환, `parse_*_or`, `remove_prefix`/`remove_suffix`, Unicode 스칼라 기준 `slice`, `is_alphabetic`, `escape_html` |
| `std/list` | `map/filter/reduce/sort/group_by/partition`, `insert`/`dedup`/`sum_by`/`take_last`/`drop_last`/`repeat`/`split_at`/`slice`, `min_max`/`first`/`last`/`stdev`/`count`/`get_or` |
| `std/map` | `get`/`insert`/`remove`/`keys`/`values`/`entries`, `invert`/`filter`/`from_entries`/`values_sorted` |
| `std/json` | `decode`/`encode`, `get_path`/`set_path`/`remove_path`/pointer, `merge_patch`, `decode_lines`/`encode_lines`(NDJSON) |
| `std/time` | 85개 함수: UTC ISO-8601, `format`/`parse_with`, `sleep_ms`(sync), `parse_duration`/`format_duration`, `weekday`/`add_days`/`parts`, `monotonic_ns`; `v0.13.0` 추가: RFC 3339 및 IANA/DST `zone_offset`/`format_rfc3339_zone`(TZif v1–v4, `VIS_TZDIR`/`TZDIR`); `v0.15.0` 추가: 7개 일등 타입 `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime` + 63개 함수, DST gap/fold `reject\|earlier\|later\|compatible`, 네이티브용 33개 시간대 tzdb 내장 폴백(WASM 미내장), method sugar `d.format()`/`i.epoch_ms()` 등 |
| `std/crypto` | SHA-256/512, HMAC-SHA256/512, `ct_eq`, hex, `random_bytes`/`random_token`/`uuid_v4`(CSPRNG: Unix `/dev/urandom`, Windows `ring`; WASI는 `VS0604` trap); `v0.13.0` 추가: `blake3`/`blake3_bytes`, `blake3_keyed`/`blake3_keyed_bytes`(32바이트 hex, 순수 Rust, 32바이트 키; derive/XOF/SIMD 미지원) |
| `std/hash` | CRC-32 IEEE |
| `std/net` | TCP connect/listen/read/write(cap 기반); `v0.13.0` 추가: UDP `udp_bind`/`udp_local_addr`/`udp_send_to`/`udp_recv_from`/`udp_close`와 DNS `resolve`(핸들 `U<n>`, `cap[Net]`, max_bytes 1..=65507, timeout 0 = 블록, 비UTF-8 ⇒ `Err`) |
| `std/http` | HTTP/1.1 keep-alive + HTTP/2 클라이언트, TLS, `gzip`; `request/get_json/...`; 서버 `serve`/`serve_once`/`resp`/`resp_bytes`/`sse`/`json`; `parse_multipart`, `get_bytes`/`get_bytes_timeout`(`v0.16.0`부터), `request_bytes`/`request_bytes_timeout`(`v0.17.0`부터), `get_resp_bytes`/`get_resp_bytes_timeout`(`v0.19.0`부터) |
| `std/sqlite` | 매개변수화 질의, `row_maps`/`row_map`/`as_*`, `transaction` |
| `std/math` | f64/i64, `gcd/lcm/is_prime`, `signum`/`clamp_int`/`min_int`/`max_int`, trig/hyperbolic |
| `std/base64` | 표준 + URL-safe; `encode_bytes`/`decode_bytes`; `encode_url_bytes`/`decode_url_bytes`(`v0.19.0`부터); `encode_url_str`/`decode_url_str`(`v0.25.0`부터) |
| `std/env` | `get`/`has`/`vars`/`os`/`arch`/`home_dir`/`temp_dir`/`get_or`/`require`/`parse` |
| `std/io` | `eprint`/`eprintln`/`is_tty`/`read_stdin` |
| `std/rand` | 시드 기반 PRNG(결정적, CSPRNG 아님): `int`/`float`/`bool`/`bytes`/`uuid`/`choice`/`shuffle` |
| `std/url` | `encode`/`decode`/`parse`/`parse_query`/`build_query`/`join` |
| `std/csv` | RFC 4180 parse/encode, `column`/`records`/`encode_records`, 사용자 지정 delimiter, `stream` |
| `std/regex` | `is_match`/`find`/`replace_*`/`split`/`captures`/`captures_all`/`escape`(`regex-lite`) |
| `std/proc` | `run`/`run_with`/`run_out`/`run_with_out`(`ProcOut`), `spawn`/`spawn_with`(timeout/idle/stderr/process-group), `pid`/`exit` |
| `std/bytes` | 실제 `bytes`: `len/slice/concat/from_*`/`to_str`/`hex`/`list`, endian `read/write_u16/32/64_le/be`, `get`, `split`/`replace`(`v0.23.0`부터), `join`/`split_once`/`rsplit_once`(`v0.24.0`부터), `rsplit`/`replace_first`/`replace_last`(`v0.25.0`부터), `trim`/`trim_start`/`trim_end`(`v0.26.0`부터), `last_index_of`/`contains`/`count`(`v0.27.0`부터), `trim_matches`/`trim_start_matches`/`trim_end_matches`(`v0.28.0`부터), `trim_ascii`/`trim_ascii_start`/`trim_ascii_end`(`v0.29.0`부터), `splitn`/`replace_n`(`v0.30.0`부터), `eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`(`v0.31.0`부터), `starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`(`v0.32.0`부터), `find_ignore_ascii_case`/`contains_ignore_ascii_case`(`v0.33.0`부터), `count_ignore_ascii_case`(`v0.34.0`부터), `rsplitn`(`v0.35.0`부터), `split_inclusive`(`v0.36.0`부터), `split_terminator`(`v0.37.0`부터), `is_ascii`/`is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace`(`v0.38.0`부터), `is_ascii_hexdigit`/`is_ascii_lowercase`/`is_ascii_uppercase`/`is_ascii_control`/`is_ascii_graphic`/`is_ascii_punctuation`(`v0.39.0`부터), `is_empty`/`repeat`/`reverse`(`v0.40.0`부터), `remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`(`v0.41.0`부터), `chunks`/`windows`(`v0.42.0`부터), `chunks_exact`/`rchunks`(`v0.43.0`부터) |
| `std/toml` | decode/encode 부분 집합(테이블, dotted key, 테이블 배열, inline table); `v0.13.0` 추가: RFC 3339 offset date-time을 정규화 문자열로 decode/encode; `v0.15.0` 추가: local date/time/local date-time을 정규화 문자열로 decode/encode(`1979-05-27`, `07:32:00`, `1979-05-27T07:32:00.123`) |
| `std/args` | CLI spec `long|short:kind=default`를 `Json`으로 파싱, `--`/`--k=v`/결합 플래그 지원 |
| `std/log` | `debug/info/warn/error/with_fields`, `VIS_LOG_LEVEL` 필터링, `VIS_LOG_FORMAT=text|json` |
| `std/ini` | 평면 `section.key` INI parse/encode, `;`/`#` 주석 |
| `std/semver` | `is_valid`/`compare`(SemVer 2.0.0, build metadata 무시) |
| `std/bit` | `band`/`bor`/`bxor`/`bnot`/`shl`/`shr`/`ushr` |
| `std/term` | `supports_color`/`paint`/`table`/`width` |
| `std/text` | `v0.13.0` 추가: `normalize`(NFC/NFD/NFKC/NFKD), 근사 `casefold`, UAX #29 근사 `graphemes`, `word_count` |
| `std/compress` | `v0.13.0` 추가: `bytes` 대상 gzip/zlib(`gzip_encode`/`gzip_decode`/`zlib_encode`/`zlib_decode`; `MultiGzDecoder`, 64 MiB 상한). `v0.20.0` 추가: 원시 DEFLATE RFC 1951(`deflate_encode`/`deflate_decode`, 64 MiB 상한). `v0.21.0` 추가: `gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level`(레벨 0..=9, 범위 밖 ⇒ `Err`) |
| `std/coll` | `v0.13.0` 추가: `sorted_insert`/`sorted_remove`/`merge_sorted`(`Result[list[T], Error]`, 미정렬/`NaN` 시 오류), `rotate_left`/`rotate_right`(`list[T]`) |
| `std/testing` | `v0.13.0` 추가: `assert_eq`/`assert_ne`/`assert_true`/`assert_false`/`assert_ok`/`assert_err`(`Result[(), Error]`, panic 없음) |
| `std/shell` | `v0.13.0` 추가: POSIX/Windows argv quote/join/split 순수 함수(`Result[..., Error]`, NUL ⇒ `Err`, 확장 없음, `cmd.exe` 이스케이프 아님) |

> 릴리스 참고: **`v0.91.0`** (2026-12-30)은 **대형 기능 릴리스**입니다: `std/decimal`(16개 정확한 소수 함수, `Decimal { mantissa, scale }`, `scale 0..=18`, 정규화, 0에서 먼 쪽으로 반올림, 잘못된 데이터/오버플로/0 나눗셈은 `Err`), 바이너리 HTTP multipart `http.parse_multipart_bytes`/`http.multipart_encode`(`MultipartPart`, 원본 바이트 보존), 리디렉션 GET bytes `http.get_resp_bytes_redirect`/`http.get_resp_bytes_redirect_timeout`(최대 5회, 4xx/5xx/304 포함 최종 응답, 2xx gzip 해제, 동기 H1/H2 + async), 루프 레이블 `ten: for/while/loop` + `break ten`/`continue ten`(정적 레이블 검사, interpreter ≡ VM, `defer`/`scope` 유지). **API-STD = 685/36** (`685 = 286 Result + 70 Option + 329 비채널`); `API-CODES = 59`, `VBC1 = 2`, ABI v3, lock v4, `Value` 32B, `unsafe` 0건, 새 Cargo 의존성 없음, `vis migrate` 없음; `v0.91.0` 태그만, `1.0.0` 없음; 자세히 [`docs/vi/nang-cap-0.90-tinh-nang-0.91.md`](docs/vi/nang-cap-0.90-tinh-nang-0.91.md).

> 릴리스 참고(이전 버전): **`v0.90.0`** (2026-12-26)은 **아키텍처 & 성능(`bytes` 비교/affix 및 ASCII 대소문자 빠른 경로 확장)** 릴리스입니다(**API/ABI/format 변경 없음**, `vis migrate` 없음, `v0.90.0` 태그만, `1.0.0` 없음): `bytes_contains_nhanh`에 `eq_ignore_ascii_case`/`strip_prefix`/`strip_suffix`/`remove_prefix`/`remove_suffix`, `coll_nhanh`에 `bytes.to_ascii_lowercase`/`to_ascii_uppercase` 추가 — 인수 1회 평가, stdlib 동일 의미론, R5c `format!` 2회 + `Vec` args + 디스패치 제거; VM 불변. 릴리스 바이너리 A/B(`taskset -c 3`, 21쌍, `--interp --time --no-cache --unlimited-budget`): bytesaffix 293→148 ms (−49.49%, 145 ms), strreplace −3.57% (2 ms), collops +4.55% (3 ms), strmisc +2.11% (2 ms), strsplit −1.68% (3 ms), strlookup +1.35% (3 ms), listmap +1.17% (2 ms), bytesidx +0.89% (1 ms), bytesops 0.00%, strparse −1.32% (2 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts 0.00%, strends −1.82% (1 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 −1.11% (4 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +2.99% (2 ms), opt-bench −4.17% (1 ms), mapbench 0.00%, stdout 일치. 불변식: `API-STD 665/35`, `API-CODES = 59`, `VBC1 = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `Value` 32B, `unsafe` 0건, ADR-043 예외, `rusqlite =0.37.0` 고정; 역사 `v0.89.0 = 665/35`, `v0.88.0 = 665/35`; 캐시 레이블 `0.90.0+v090-2026-12-26-0.90-bytes-affix-case-fast-path`; 비목표: 새 API 없음·의미론 변경 없음, soak 24h 미실행. 자세히: [`docs/vi/nang-cap-0.89-baffix-0.90.md`](docs/vi/nang-cap-0.89-baffix-0.90.md).

---
## 6. 더 알아보기 및 문서

- [`CHEAT-SHEET-ViScript.md`](CHEAT-SHEET-ViScript.md) - ViScript ↔ Python ↔ Rust ↔ TS/JS 상세 참조표입니다.
- [`web/server/static/content/examples/`](web/server/static/content/examples/) - 실행 가능한 예제 모음: `xin-chao.vis`, `var-vong-lap.vis`(var/range), `ham.vis`, `danh-sach.vis`, `danh-sach-nang-cao.vis`(min_by/max_by/count/remove_at), `don-vi.vis`, `test.vis`, `bao-cao-lop.vis`, `cli-chao.vis`, `csv-join.vis`, `args-log.vis`(args+log+env), `toml-config.vis`(TOML+merge_patch), `tsv-report.vis`(CSV delimiter TSV), `etl-sqlite.vis`(CSV→SQLite), `log-analyzer.vis`(regex captures), `version-gate.vis`(SemVer gate), `bao-cao-so.vis`(group_by + math), `json-cau-hinh.vis`(fs/JSON), `chuoi-unicode.vis`(scalar Unicode), `tong-hop.vis`(reduce + sort_desc + map.invert), `ten-tieng-viet.vis`(베트남어 성조 식별자), `ban-ghi-with.vis`(type + with), `enum-match.vis`(enum/match), `ket-qua-result.vis`(Result + ?), `closure-ham-bac-cao.vis`(closure/set), `bat-dong-bo-async.vis`(async/await + spawn), `trait-impl.vis`(trait/impl), `dyn-trait.vis`(dyn Trait), `kenh-chan.vis`(chan), `duong-dan.vis`(path), `chuoi-bao-cao.vis`(str), `json-sua.vis`(JSON patch), `csv-tong-hop.vis`(CSV), `url-truy-van.vis`(URL), `thoi-gian.vis`(time), `bytes-bam.vis`(bytes/SHA-256/base64), `thong-ke.vis`(list/map), `mang-echo.vis`(net loopback), `tep-walk.vis`(fs walk/glob), `don-thu-muc.vis`(fs remove_dir/remove_all), `http-get.vis`(http client + mock), `sqlite-giao-dich.vis`(transaction + NULL). 작업별 목차는 [`web/server/static/content/examples/README.md`](web/server/static/content/examples/README.md)를 참조하십시오.
- [`docs/VISUP.md`](docs/VISUP.md) - `visup`의 설치, 버전 전환, 서명 검증, 오프라인 사용에 대한 전체 안내서입니다.
- [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) - 12개 마이크로 벤치마크에서 ViScript(interp/VM), Python 3, Rust를 비교한 측정 결과와 재현 방법입니다.
- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) - `v0.91.0` 공개 안정성 계약(2026-12-30 릴리스; SemVer `0.x`)입니다.
- [`docs/vi/nang-cap-0.16-len-0.17.md`](docs/vi/nang-cap-0.16-len-0.17.md) — 0.16 → 0.17.0 업그레이드 안내(이전, 2026-12-25; 베트남어; `http.request_bytes`/`http.request_bytes_timeout` sync H1/H2 + async reactor, `{status, headers, body: bytes}` map, `599/35`(역사); 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.90-tinh-nang-0.91.md`](docs/vi/nang-cap-0.90-tinh-nang-0.91.md) — 0.90 → 0.91.0 업그레이드 안내(2026-12-30, 릴리스됨; `std/decimal`, 바이너리 multipart, 리디렉션 GET bytes, 루프 레이블; `API-STD 685/36`; 추가형·호환성 파괴 없음).
- [`docs/vi/nang-cap-0.89-baffix-0.90.md`](docs/vi/nang-cap-0.89-baffix-0.90.md) — 0.89 → 0.90.0 업그레이드 안내(2026-12-26; 릴리스됨; `bytes`의 `eq_ignore_ascii_case`/`strip_*`/`remove_*`/`to_ascii_*` 빠른 경로 확장, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.88-replace-0.89.md`](docs/vi/nang-cap-0.88-replace-0.89.md) — 0.88 → 0.89.0 업그레이드 안내(2026-12-26; 이전 릴리스; 2인수 `str.replace`/`replace_first`/`replace_last` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.87-coll-0.88.md`](docs/vi/nang-cap-0.87-coll-0.88.md) — 0.87 → 0.88.0 업그레이드 안내(2026-12-26; 이전 릴리스; 인수 없는 `map.keys`/`values`, `list.reverse`, `bytes.hex`/`list`/`reverse` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.86-misc-0.87.md`](docs/vi/nang-cap-0.86-misc-0.87.md) — 0.86 → 0.87.0 업그레이드 안내(2026-12-26; 이전 릴리스; `str` 빠른 경로 통합과 `split`/`trim_matches`/`lines`/`split_whitespace`, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.85-split-0.86.md`](docs/vi/nang-cap-0.85-split-0.86.md) — 0.85 → 0.86.0 업그레이드 안내(2026-12-26; 이전 릴리스; `str`의 `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches` 빠른 경로 확장, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.84-str-0.85.md`](docs/vi/nang-cap-0.84-str-0.85.md) — 0.84 → 0.85.0 업그레이드 안내(2026-12-26; 이전 릴리스; 단일 인수 `str`의 `find`/`rfind`/`count`/`strip_prefix`/`strip_suffix` 빠른 경로 확장, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.83-lookup-0.84.md`](docs/vi/nang-cap-0.83-lookup-0.84.md) — 0.83 → 0.84.0 업그레이드 안내(2026-12-26; 이전 릴리스; 단일 인수 `list`/`map`/`bytes` 조회 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.82-bidx-0.83.md`](docs/vi/nang-cap-0.82-bidx-0.83.md) — 0.82 → 0.83.0 업그레이드 안내(2026-12-26; 이전 릴리스; `bytes.index_of`/`count` 빠른 경로 확장, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.81-bytes-0.82.md`](docs/vi/nang-cap-0.81-bytes-0.82.md) — 0.81 → 0.82.0 업그레이드 안내(2026-12-26; 이전 릴리스; 단일 인수 `bytes` 조건자군 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.80-parse-0.81.md`](docs/vi/nang-cap-0.80-parse-0.81.md) — 0.80 → 0.81.0 업그레이드 안내(2026-12-26; 이전 릴리스; 무인수 `str.parse_int`/`str.parse_float`/`str.parse_bool` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.79-meta-0.80.md`](docs/vi/nang-cap-0.79-meta-0.80.md) — 0.79 → 0.80.0 업그레이드 안내(2026-12-26; 이전 릴리스; 무인수 `str.byte_len`/`str.char_count`/`str.reverse` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.78-upper-0.79.md`](docs/vi/nang-cap-0.78-upper-0.79.md) — 0.78 → 0.79.0 업그레이드 안내(2026-12-26; 이전 릴리스; 무인수 `str.upper`/`str.lower` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.77-trim-0.78.md`](docs/vi/nang-cap-0.77-trim-0.78.md) — 0.77 → 0.78.0 업그레이드 안내(2026-12-26; 이전 릴리스; 무인수 `str.trim`/`trim_start`/`trim_end` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.76-pred-0.77.md`](docs/vi/nang-cap-0.76-pred-0.77.md) — 0.76 → 0.77.0 업그레이드 안내(2026-12-26; 이전 릴리스; 무인수 `str` 조건자군 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.75-isascii-0.76.md`](docs/vi/nang-cap-0.75-isascii-0.76.md) — 0.75 → 0.76.0 업그레이드 안내(2026-12-26; 이전 릴리스; 무인수 `str.is_ascii()` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.74-prefix-0.75.md`](docs/vi/nang-cap-0.74-prefix-0.75.md) — 0.74 → 0.75.0 업그레이드 안내(2026-12-26; 이전 릴리스; 단일 인수 `str.starts_with`/`ends_with` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.73-contains-0.74.md`](docs/vi/nang-cap-0.73-contains-0.74.md) — 0.73 → 0.74.0 업그레이드 안내(2026-12-26; 이전 릴리스; 단일 인수 `str.contains(sub)` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.72-std-lookup-0.73.md`](docs/vi/nang-cap-0.72-std-lookup-0.73.md) — 0.72 → 0.73.0 업그레이드 안내(2026-12-26; 이전 릴리스; `StdId::from_name`을 통한 `sig_of(std/*)` O(1) 조회, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.71-set-add-0.72.md`](docs/vi/nang-cap-0.71-set-add-0.72.md) — 0.71 → 0.72.0 업그레이드 안내(2026-12-26; 이전 릴리스; 단일 인수 `set.add(v)`/`set.remove(v)` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.70-push-0.71.md`](docs/vi/nang-cap-0.70-push-0.71.md) — 0.70 → 0.71.0 업그레이드 안내(2026-12-26; 이전 릴리스; 단일 인수 `list.push(v)` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.69-pool-0.70.md`](docs/vi/nang-cap-0.69-pool-0.70.md) — 0.69 → 0.70.0 업그레이드 안내(2026-12-26; 이전 릴리스; `call_hfn_than` 임시 `Vec` 풀, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.68-set-0.69.md`](docs/vi/nang-cap-0.68-set-0.69.md) — 0.68 → 0.69.0 업그레이드 안내(2026-12-26; 이전 릴리스; 단일 인수 `set.union/intersect/diff` 빠른 경로 + `set` helper 공통화, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.67-len-0.68.md`](docs/vi/nang-cap-0.67-len-0.68.md) — 0.67 → 0.68.0 업그레이드 안내(2026-12-26; 이전 릴리스; 단일 인수 `set.has(k)` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.66-len-0.67.md`](docs/vi/nang-cap-0.66-len-0.67.md) — 0.66 → 0.67.0 업그레이드 안내(2026-12-26; 이전 릴리스; 인수 없는 `.is_empty()` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.65-len-0.66.md`](docs/vi/nang-cap-0.65-len-0.66.md) — 0.65 → 0.66.0 업그레이드 안내(2026-12-26; 이전 릴리스; ASCII 문자열 `.len()` 고속화, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.64-len-0.65.md`](docs/vi/nang-cap-0.64-len-0.65.md) — 0.64 → 0.65.0 업그레이드 안내(2026-12-26; 이전 릴리스; 단일 인수 `map.get`/`has` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.63-len-0.64.md`](docs/vi/nang-cap-0.63-len-0.64.md) — 0.63 → 0.64.0 업그레이드 안내(2026-12-26; 이전 릴리스; 인수 없는 `.len()` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.62-len-0.63.md`](docs/vi/nang-cap-0.62-len-0.63.md) — 0.62 → 0.63.0 업그레이드 안내(2026-12-26; 이전 릴리스; 단순 변수 복합 대입 `x += rhs` 빠른 경로, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.61-len-0.62.md`](docs/vi/nang-cap-0.61-len-0.62.md) — 0.61 → 0.62.0 업그레이드 안내(2026-12-26; 이전 릴리스; 10진 정수 리터럴 빠른 경로 + `_` 없는 float 임시 할당 제거, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.60-len-0.61.md`](docs/vi/nang-cap-0.60-len-0.61.md) — 0.60 → 0.61.0 업그레이드 안내(2026-12-26; 이전 릴리스; `xs[i]=v` env 직접 쓰기, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.59-len-0.60.md`](docs/vi/nang-cap-0.59-len-0.60.md) — 0.59 → 0.60.0 업그레이드 안내(2026-12-26; 이전 릴리스; `HExpr::Interp` O(1) 용량 추정, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.58-len-0.59.md`](docs/vi/nang-cap-0.58-len-0.59.md) — 0.58 → 0.59.0 업그레이드 안내(2026-12-26; 이전 릴리스; `int` 비교 + `%` fast path, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.57-len-0.58.md`](docs/vi/nang-cap-0.57-len-0.58.md) — 0.57 → 0.58.0 업그레이드 안내(2026-12-26; 이전 릴리스; `HExpr::Interp` 사전 할당, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.56-len-0.57.md`](docs/vi/nang-cap-0.56-len-0.57.md) — 0.56 → 0.57.0 업그레이드 안내(2026-12-26; 이전 릴리스; `worker_tick` inline guard + `worker_tick_cham`, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.55-len-0.56.md`](docs/vi/nang-cap-0.55-len-0.56.md) — 0.55 → 0.56.0 업그레이드 안내(2026-12-26; 이전 릴리스; `charge`를 inline fast-path + `charge_cham`으로 분리, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.54-len-0.55.md`](docs/vi/nang-cap-0.54-len-0.55.md) — 0.54 → 0.55.0 업그레이드 안내(2026-12-26; 이전 릴리스; 예산 꺼짐 시 `charge` 생략, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.53-len-0.54.md`](docs/vi/nang-cap-0.53-len-0.54.md) — 0.53 → 0.54.0 업그레이드 안내(2026-12-26; 이전 릴리스; `x = x + rhs` fast-path, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.52-len-0.53.md`](docs/vi/nang-cap-0.52-len-0.53.md) — 0.52 → 0.53.0 업그레이드 안내(2026-12-26; 이전 릴리스; 아키텍처 & 성능(assign-var fast-path + inline value-ops), `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.51-len-0.52.md`](docs/vi/nang-cap-0.51-len-0.52.md) — 0.51 → 0.52.0 업그레이드 안내(2026-12-26; 이전 릴리스; 아키텍처 & 성능(`HExpr::Bin`의 `int op int` fast-path), `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.50-len-0.51.md`](docs/vi/nang-cap-0.50-len-0.51.md) — 0.50 → 0.51.0 업그레이드 안내(2026-12-26; 이전 릴리스; 아키텍처 & 성능(`assign_depth` fast-path), `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.49-len-0.50.md`](docs/vi/nang-cap-0.49-len-0.50.md) — 0.49 → 0.50.0 업그레이드 안내(2026-12-26; 이전 릴리스; 아키텍처 & 성능(interpreter 내부 심볼 테이블 FNV 해시), `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.48-len-0.49.md`](docs/vi/nang-cap-0.48-len-0.49.md) — 0.48 → 0.49.0 업그레이드 안내(2026-12-26; 이전 릴리스; 아키텍처 & 성능(interpreter 핫패스), `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.47-len-0.48.md`](docs/vi/nang-cap-0.47-len-0.48.md) — 0.47 → 0.48.0 업그레이드 안내(2026-12-26; 이전 릴리스; 아키텍처 & 성능(비활성 예산 fast-path), `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.46-len-0.47.md`](docs/vi/nang-cap-0.46-len-0.47.md) — 0.46 → 0.47.0 업그레이드 안내(2026-12-26; 이전 릴리스; 아키텍처 & 성능(interpreter `EnvMap` FNV 해시), `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.45-len-0.46.md`](docs/vi/nang-cap-0.45-len-0.46.md) — 0.45 → 0.46.0 업그레이드 안내(2026-12-26; 이전 릴리스; 아키텍처 & 성능(`Show`/JSON 포맷) 임시 할당 없음, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.44-len-0.45.md`](docs/vi/nang-cap-0.44-len-0.45.md) — 0.44 → 0.45.0 업그레이드 안내(2026-12-26; 이전 릴리스; 아키텍처 & 성능(문자열 보간) `show_into`, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.43-len-0.44.md`](docs/vi/nang-cap-0.43-len-0.44.md) — 0.43 → 0.44.0 업그레이드 안내(2026-12-26; 이전 릴리스; 아키텍처 & 성능 `stream_pull` 리팩터, `API-STD 665/35` 불변; 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.42-len-0.43.md`](docs/vi/nang-cap-0.42-len-0.43.md) — 0.42 → 0.43.0 업그레이드 안내(2026-12-26; 이전 릴리스; `bytes.chunks_exact`/`bytes.rchunks`, `API-STD 665/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.41-len-0.42.md`](docs/vi/nang-cap-0.41-len-0.42.md) — 0.41 → 0.42.0 업그레이드 안내(2026-12-26; 이전 릴리스; `bytes.chunks`/`bytes.windows`, `API-STD 663/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.40-len-0.41.md`](docs/vi/nang-cap-0.40-len-0.41.md) — 0.40 → 0.41.0 업그레이드 안내(2026-12-26; 이전 릴리스; `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` 바이너리, `API-STD 661/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.39-len-0.40.md`](docs/vi/nang-cap-0.39-len-0.40.md) — 0.39 → 0.40.0 업그레이드 안내(이전 릴리스, 2026-12-26; `bytes.is_empty`/`repeat`/`reverse` 바이너리, `API-STD 657/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.38-len-0.39.md`](docs/vi/nang-cap-0.38-len-0.39.md) — 0.38 → 0.39.0 업그레이드 안내(이전 릴리스, 2026-12-25; `bytes.is_ascii_*` ASCII 분류 바이너리, `API-STD 654/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.37-len-0.38.md`](docs/vi/nang-cap-0.37-len-0.38.md) — 0.37 → 0.38.0 업그레이드 안내(이전 릴리스, 2026-12-25; `bytes.is_ascii*` 바이너리, `API-STD 648/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.36-len-0.37.md`](docs/vi/nang-cap-0.36-len-0.37.md) — 0.36 → 0.37.0 업그레이드 안내(이전 릴리스, 2026-12-25; `bytes.split_terminator` 바이너리, `API-STD 643/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.35-len-0.36.md`](docs/vi/nang-cap-0.35-len-0.36.md) — 0.35 → 0.36.0 업그레이드 안내(이전 릴리스, 2026-12-25; `bytes.split_inclusive` 바이너리, `API-STD 642/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.34-len-0.35.md`](docs/vi/nang-cap-0.34-len-0.35.md) — 0.34 → 0.35.0 업그레이드 안내(이전 릴리스, 2026-12-25; `bytes.rsplitn` 바이너리, `API-STD 641/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.33-len-0.34.md`](docs/vi/nang-cap-0.33-len-0.34.md) — 0.33 → 0.34.0 업그레이드 안내(이전 릴리스, 2026-12-25; `bytes.count_ignore_ascii_case` 바이너리, `API-STD 640/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.32-len-0.33.md`](docs/vi/nang-cap-0.32-len-0.33.md) — 0.32 → 0.33.0 업그레이드 안내(이전 릴리스, 2026-12-25; `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case` 바이너리, `API-STD 639/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.31-len-0.32.md`](docs/vi/nang-cap-0.31-len-0.32.md) — 0.31 → 0.32.0 업그레이드 안내(이전 판, 2026-12-25; `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` 바이너리, `API-STD 637/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.30-len-0.31.md`](docs/vi/nang-cap-0.30-len-0.31.md) — 0.30 → 0.31.0 업그레이드 안내(이전 판, 2026-12-25; `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` 바이너리, `API-STD 635/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.29-len-0.30.md`](docs/vi/nang-cap-0.29-len-0.30.md) — 0.29 → 0.30.0 업그레이드 안내(이전 판, 2026-12-25; `bytes.splitn`/`bytes.replace_n` 바이너리, `API-STD 632/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.28-len-0.29.md`](docs/vi/nang-cap-0.28-len-0.29.md) — 0.28 → 0.29.0 업그레이드 안내(이전 판, 2026-12-25; `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end` 바이너리, `API-STD 630/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.27-len-0.28.md`](docs/vi/nang-cap-0.27-len-0.28.md) — 0.27 → 0.28.0 업그레이드 안내(이전 릴리스, 2026-12-25; `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches` 바이너리, `API-STD 627/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.26-len-0.27.md`](docs/vi/nang-cap-0.26-len-0.27.md) — 0.26 → 0.27.0 업그레이드 안내(이전 릴리스, 2026-12-25; `bytes.last_index_of`/`contains`/`count` 바이너리, `API-STD 624/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.25-len-0.26.md`](docs/vi/nang-cap-0.25-len-0.26.md) — 0.25 → 0.26.0 업그레이드 안내(이전 릴리스, 2026-12-25; `bytes.trim`/`trim_start`/`trim_end` 바이너리, `API-STD 621/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.24-len-0.25.md`](docs/vi/nang-cap-0.24-len-0.25.md) — 0.24 → 0.25.0 업그레이드 안내(이전 릴리스, 2026-12-25; `bytes.rsplit`/`replace_first`/`replace_last` 바이너리, `API-STD 618/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.23-len-0.24.md`](docs/vi/nang-cap-0.23-len-0.24.md) — 0.23 → 0.24.0 업그레이드 안내(이전, 2026-12-25; `bytes.join`/`split_once`/`rsplit_once` 바이너리, `API-STD 615/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.22-len-0.23.md`](docs/vi/nang-cap-0.22-len-0.23.md) — 0.22 → 0.23.0 업그레이드 안내(이전, 2026-12-25; `bytes.split`/`bytes.replace` 바이너리, `API-STD 612/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.21-len-0.22.md`](docs/vi/nang-cap-0.21-len-0.22.md) — 0.21 → 0.22.0 업그레이드 안내(이전, 2026-12-25; `base64.encode_url_str`/`decode_url_str` `str`용 URL-safe 무패딩, 엄격 UTF-8, `API-STD 610/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.20-len-0.21.md`](docs/vi/nang-cap-0.20-len-0.21.md) — 0.20 → 0.21.0 업그레이드 안내(이전, 2026-12-25; `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` 레벨 0..=9, `API-STD 608/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.19-len-0.20.md`](docs/vi/nang-cap-0.19-len-0.20.md) — 0.19 → 0.20.0 업그레이드 안내(이전, 2026-12-25; `compress.deflate_encode`/`deflate_decode` 원시 DEFLATE RFC 1951, `API-STD 605/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.18-len-0.19.md`](docs/vi/nang-cap-0.18-len-0.19.md) — 0.18 → 0.19.0 업그레이드 안내(이전, 2026-12-25; `base64.encode_url_bytes`/`decode_url_bytes`, base64/hex 인코딩 최적화, `API-STD 603/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.17-len-0.18.md`](docs/vi/nang-cap-0.17-len-0.18.md) — 0.17 → 0.18.0 업그레이드 안내(이전, 2026-12-25; 베트남어; `http.get_resp_bytes`/`get_resp_bytes_timeout` 바이너리 GET status+headers+body, `base64` 디코드 −76%, `601/35`; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.15-len-0.16.md`](docs/vi/nang-cap-0.15-len-0.16.md) — 이전 업그레이드 안내 0.15 → 0.16.0(2026-12-25; `http.get_bytes*` sync+async, `http.parse_multipart`(`filename*`/obs-fold/CTL), json/toml/stream 최적화, INI 수정, lint `--fix` L003, 고정 상수 검사, fuzz/soak; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.14-len-0.15.md`](docs/vi/nang-cap-0.14-len-0.15.md) — 이전 업그레이드 안내 0.14 → 0.15.0(2026-12-21; `select:`, `Error.kind`/`code`, `std/sync` 26개 함수, HTTP SSE/drain, 시그널/취소, 플러그인 stress, wasm; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.13-len-0.14.md`](docs/vi/nang-cap-0.13-len-0.14.md) — 0.13 → 0.14.0 업그레이드 안내(2026-12-19 릴리스; 베트남어; 7개 일등 시각 타입, 63개 `std/time` 함수, `v0.14.0: 565/34`, DST gap/fold, IANA tzdb + 33개 시간대 내장 폴백, method sugar, TOML local date-time; 추가형, 호환성 파괴 없음).
- [`docs/vi/nang-cap-0.12-len-0.13.md`](docs/vi/nang-cap-0.12-len-0.13.md) — 역사: 0.12 → 0.13.0 업그레이드 안내(2026-12-19 릴리스; 실제 `ref[T]`/`weak[T]`, `defer`, API-STD 502/34, `vis lint`, JUnit/SARIF/snapshot, REPL/LSP auto-import, 플러그인 ABI v3, `cap[Env]`/`cap[Term]` 강제, `std/time` IANA/DST, 지연 stream adapter, `Default`/`Ord`/`Hash` derives, `vis run --profile` 포함).
- [`docs/SPEC.md`](docs/SPEC.md) 및 [`docs/SPEC-lex.md`](docs/SPEC-lex.md) - 어휘, 구문, 타입 시스템, 권한, CLI에 대한 전체 규범 사양입니다.
- [`editors/vscode/README.md`](editors/vscode/README.md) - VS Code 확장 설치 및 설정 안내입니다.

---

## 소스에서 빌드

소스 코드 저장소에서 직접 빌드하려면 **Rust `1.100.1`**이 필요합니다(저장소는 [`rust-toolchain.toml`](rust-toolchain.toml)로 툴체인을 고정합니다. 설치: <a href="https://rustup.rs" target="_blank" rel="noopener noreferrer">rustup.rs</a>).

```sh
git clone https://github.com/vifast-oss/ViScript.git
cd ViScript
./vis run web/server/static/content/examples/xin-chao.vis
```

Windows에서는 이 절의 `sh` 명령을 **Git Bash** 또는 **WSL**에서 실행하십시오(PowerShell은 `./` 형식의 sh 스크립트를 직접 해석하지 않습니다).

릴리스 바이너리 패키징(내부 테스트 바이너리 제외):

```sh
./bin/vis-release
```

### 저장소 구조 및 기여

- `crates/` - 메인 워크스페이스의 24개 Rust crate(`0.91.0` 2026-12-30 릴리스), 5계층 DAG 아키텍처, `unsafe` 0건.
- `vis-host-wasm/` - WASI 러너(`wasm32-wasip1`)용 독립 워크스페이스.
- `bin/` - 개발 및 릴리스 도구 모음(`vis`, `vis-dev`, `vis-release`, `vis-targets`, …).
- `docs/`, `web/server/static/content/examples/`, `test/`, `editors/vscode/` - 사양, 예제, 테스트 스위트, VS Code 확장.

PR을 제출하기 전에 필수 게이트 `./vis-dev gate --fast`를 실행하고 [`CONTRIBUTING.md`](CONTRIBUTING.md) 및 [`AGENTS.md`](AGENTS.md)를 읽어 주십시오. README의 ViScript 코드 블록은 GitHub 임시 구문 강조를 위해 ``python title="ViScript"`` fence를 사용하며([`infra/linguist/`](infra/linguist/ 참고)), `python3 test/readme-examples.py`로 자동 검증됩니다.

## 라이선스

소스 코드는 이중 라이선스 **MIT OR Apache-2.0**으로 배포됩니다.

[`resources/brand/`](resources/brand/)의 로고, 워드마크, 브랜드 자산은 위 두 라이선스의 적용 범위에 **포함되지 않습니다**. [`TRADEMARKS.md`](TRADEMARKS.md)를 참조하십시오.
