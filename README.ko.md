<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
<p align="center">
  <img src="resources/brand/viscript-icon.svg" alt="ViScript" width="104" height="104">
</p>

<p align="center">
  🇻🇳 <a href="README.md">Tiếng Việt</a> · 🇬🇧 <a href="README.en.md">English</a> · 🇯🇵 <a href="README.ja.md">日本語</a> · 🇨🇳 <a href="README.zh.md">简体中文</a> · 🇰🇷 <strong>한국어</strong>
</p>

# ViScript

**현대적이고 안전하며 바로 사용하기 쉬운 프로그래밍 언어 - Python처럼 간결한 문법, Rust 같은 정적 타입 검사, 베트남어로 이름 짓기와 오류 진단 지원.**

버전: **`v0.8.0`** · 현재 공개 릴리스 (2026-12-17) · 이전 <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.7.0" target="_blank" rel="noopener noreferrer"><code>v0.7.0</code></a> · 포인터 없음, `unsafe` 없음, 클래스 상속 없음 · `vis run` 한 명령으로 실행.

웹에서 바로 시도(플레이그라운드, REPL, 미니 게임, 23개 강의 투어): <a href="https://viscript.vifast.org/" target="_blank" rel="noopener noreferrer">https://viscript.vifast.org/</a> · 최신 릴리스 다운로드: <a href="https://github.com/vifast-oss/ViScript/releases/latest" target="_blank" rel="noopener noreferrer">GitHub Releases</a>.

---

## 1. 설치

가장 빠른 방법은 버전 관리자 **`visup`**을 설치하는 것입니다 - 공식 릴리스를 자동으로 다운로드하고, 필수 SHA-256 검증을 수행하며, `vis` 명령을 설치합니다(Rust 설치나 직접 컴파일 불필요).

### Linux 및 macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

설치 프로그램은 `visup`을 설치하고, stable 채널의 최신 툴체인을 다운로드하여 기본값으로 설정합니다.
새 `PATH`를 적용하려면 새 터미널을 여세요(설치 프로그램이 `$SHELL`에 따라 `~/.zshrc` 또는 `~/.bashrc`/`~/.profile`을 고르고 로드 명령을 출력합니다).
또는 현재 터미널에 `export PATH="$HOME/.vis/bin:$PATH"`를 추가하세요. 같은 한 줄 명령을 언제든 다시 실행하면 `visup`과 툴체인이 모두 업데이트됩니다(`visup self update` + `visup update stable`).

### Windows (PowerShell)

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

*(PowerShell을 다시 열면 새 `PATH`가 적용되며, 또는 `$env:USERPROFILE\.vis\bin`을 `PATH`에 추가하세요. 업데이트하려면 위 두 줄을 다시 실행하세요.)*

> **ViScript가 처음인가요?** [빠른 시작](docs/ko/getting-started.md)을 읽으세요 - 설치부터 첫 프로그램까지 5분, 알아야 할 종료 코드 표와 실제 제한을 함께 다룹니다.

### 설치 후 확인

```sh
vis --version     # vis 0.8.0
visup --version   # visup 0.8.0 (+net-sig) (+embedded-key 6b8cd006…)
```

### VS Code 유틸리티 (선택 사항)

<a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.8.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.8.0</code></a>에서 `viscript-0.8.0.vsix`를 다운로드해 설치하면 구문 강조, 자동 완성(`.` 뒤에서도), 정의로 이동, `vis lsp`를 통한 즉각적인 오류 보고를 사용할 수 있습니다:

```sh
code --install-extension viscript-0.8.0.vsix
```

> **오프라인 설치 또는 바이너리 직접 다운로드:** <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.8.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.8.0</code></a>의 릴리스 파일, [`docs/VISUP.md`](docs/VISUP.md) 안내, 또는 [소스에서 빌드](#소스에서-빌드)를 참조하세요. macOS 바이너리는 아직 Apple이 공식 서명하지 않았습니다. Gatekeeper가 브라우저 다운로드를 차단하면 `xattr -d com.apple.quarantine <vis-경로>`로 격리를 해제하세요.

---

## 2. 60초 안에 바로 사용하기

### 방법 1 - `.vis` 파일 바로 실행

`hello.vis` 파일을 만드세요:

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

식을 입력해 바로 실행하고, `:type <식>`으로 타입을 보고, `:help`로 명령을 확인하며, `:quit`으로 종료하세요.

**설치 없이 브라우저에서 시도**: `bin/vis-web-build --apply`로 플레이그라운드를 빌드한 뒤 브라우저에서 `web/dist/`를 여세요(플레이그라운드가 탭 안에서 WASM으로 실행되며 [`web/server/static/examples.json`](web/server/static/examples.json)의 수업이 포함됩니다).

### 방법 3 - 완성된 프로젝트 만들기

```sh
vis new my-app
cd my-app
vis run               # 프로그램 실행 (vis.toml의 entry `src/main.vis`)
vis check             # 실행하지 않고 구문과 타입 검사
vis test              # 테스트 스위트 실행 (tests/smoke.vis)
vis bench             # bench fn 벤치마크 실행
vis fmt --write .     # 소스 서식 정규화
```

---

## 3. 일상 사용 안내

### 명령줄 인수 전달

`--` 뒤에 프로그램 인수를 넣고 `main(args: list[str])`로 받습니다:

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

`vis run -e '<코드>'`는 인라인 소스를 실행하며, 파일을 만들 필요도 없고 바이트코드 캐시도 사용하지 않습니다:

```sh
vis run -e 'print("안녕하세요, ViScript!")'
vis run --interp -e 'print(1 + 2)'   # HIR 인터프리터 엔진(참조/디버그)
```

스크립트 첫 줄의 `#!...`는 `#` 주석처럼 무시되므로 shebang을 쓸 수 있습니다:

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

기본적으로 `vis run`/`vis test`/`vis bench`는 **바이트코드 가상 머신**에서 실행됩니다(인터프리터 엔진보다 4–19배 빠르고, 다음 실행을 위해 바이트코드 캐시를 자동 저장합니다). `--interp`를 추가하면 HIR 인터프리터(참조/디버그 엔진)로 실행합니다. 레거시 `--vm` 플래그는 제거되었습니다(알 수 없는 플래그로 거부, 종료 코드 2).

```sh
vis run hello.vis
vis run --interp hello.vis   # 참조 엔진(더 느림)
```

### `cap[...]` 권한으로 안전하게 파일 읽기/쓰기

`v0.1.0`부터 ViScript는 **기본 권한 보호(`--strict-caps`)를 켭니다**: 프로그램은 `main`에 권한 `cap[...]`를 선언하지 않으면 마음대로 파일을 읽거나 쓰거나 네트워크를 호출할 수 없습니다:

```python title="ViScript"
use std/fs

fn main(data: cap[Dir] @ p"./data") -> Result[(), Error]:
    let content = fs.read("./data/notes.txt")?
    print(content)
    Ok(())
```

`./data/notes.txt`가 있을 때 실행하거나, `--grant`로 `data` 권한의 루트를 확장하세요(여기서는 코드의 `./data/...` 경로가 cap 안에 있도록 `.`):

```sh
vis run read.vis --grant data=.
```

- 실행 전에 프로그램이 요구하는 권한을 확인하려면: `vis run --dry read.vis`.
- 빠른 실험 스크립트를 쓸 때 권한 검사를 일시적으로 끄려면 `--no-strict-caps`를 추가하세요(또는 경고만 출력하려면 `--audit-caps`).
- Linux에서는 `--sandbox`를 추가해 Linux 커널 Landlock 기반 파일 시스템 격리 계층을 켤 수 있습니다.

### 즉각적인 오류 이해와 수정

모든 컴파일 또는 런타임 오류에는 명확한 `VSxxxx` 코드가 있습니다:

```text
prog.vis:3:7: error VS0414: 연산자 `+`: `str`과(와) `int`의 타입/단위가 일치하지 않습니다
```

상세 설명을 조회하세요(베트남어, English, 日本語 지원):

```sh
vis explain VS0412
vis explain --lang en VS0412
vis explain --list
```

### 패키지 관리 (`vis add`, `vis pkg`) 및 버전 (`visup`)

```sh
vis add <name>[@<req>]          # vis.toml + vis.lock에 추가하고 저장소로 가져오기
vis add github:user/repo@v0.2.0 # GitHub에서 직접 추가(레지스트리 불필요)
vis remove <name>               # 패키지 제거 및 vis.lock 갱신
vis sync                        # vis.toml + vis.lock을 $VIS_HOME/store로 동기화
vis update                      # 기존 제약 범위 내에서 갱신
vis pkg vendor                  # 오프라인용으로 ./vendor에 복사
vis pkg verify                  # manifest/tree 무결성(및 서명) 검증
vis pkg pack | publish | keygen # 패키징, Sparse Index 게시, 키 생성

visup install stable            # visup-channel2 채널에서 툴체인 설치
visup check                     # 채널 최신 버전 확인
visup update                    # 갱신(이미 최신이면 멱등)
visup self update               # visup 자체 갱신
visup doctor                    # VIS_HOME/툴체인/shim 진단
visup show                      # 사용 중인 vis 버전 표시
```

`visup` 데이터는 단일 `$VIS_HOME`(기본값 `~/.vis`)에 저장되며, 프로젝트 툴체인은 `vis.toml`의
`[toolchain] vis = "..."`로 고정합니다. 자세한 내용: [`docs/VISUP.md`](docs/VISUP.md).

### 자주 쓰는 명령 요약

| 명령 | 용도 |
|---|---|
| `vis run [플래그] <파일.vis> [-- 인수…]` | 프로그램 실행(기본 **VM**; `-e <코드>`, `--interp`, `--stdin`, `--time`, `--grant`, `--dry`, `--sandbox`, `--workers N`) |
| `vis <파일.vis\|.vish\|.visb> [-- 인수…]` | `vis run`처럼 자동 라우팅 |
| `vis check [--stdin] [--json] <파일…>` | 실행하지 않고 구문과 타입 검사 |
| `vis test [--interp] [--filter <이름>] [경로]` | `test fn` 함수와 픽스처 실행(기본 **VM**) |
| `vis bench [--interp] [--filter <이름>] [--list] [--json] [경로]` | `bench fn` 마이크로 벤치마크 측정(기본 **VM**, 프로세스 내 타이밍) |
| `vis add <spec> … \| vis remove <이름> \| vis sync \| vis update` | 패키지 추가/제거/동기화/갱신(`vis.toml` + `vis.lock` v4) |
| `vis fmt [--write\|--check [--diff\|--stat\|--json\|--list]] <파일\|폴더>` | 소스 포맷(`--normalize-space`, `--normalize-use` 지원) |
| `vis new <폴더> [--template bin\|lib\|http\|cli\|etl]` | 샘플 프로젝트 구조 빠르게 생성 (`vis.toml`, `.gitignore`, `src/`, `tests/smoke.vis` 포함) |
| `vis init [--lib\|--bin]` | 현재 디렉터리에 `vis.toml` + `.gitignore` 초기화 (소스는 덮어쓰지 않음) |
| `vis watch [--once] <check\|run\|test> <파일> [-- 인수…]` | 파일 변경 시 자동 재실행(폴링, 디바운스) |
| `vis bundle <파일.vis> [-o out.visb] [--force]` | 전체 모듈 그래프를 하나의 `.visb` 파일로 패키징 |
| `vis repl` | 한 줄씩 대화형 실행 환경 열기 |
| `vis explain [--lang vi\|en\|ja\|zh\|ko\|all] <VSxxxx>` | 오류 코드 상세 설명 (5개 언어) |
| `vis doc <경로\|--std> [--format md\|json\|html] [--out <디렉터리>] [--module <이름>] [--public-only]` | `##` 주석에서 Markdown/JSON/HTML 문서 생성 또는 `std.*` 조회 |
| `vis pkg <명령>` | 레지스트리 게시 및 관리(`pack`, `publish`, `vendor`, `list`, `tree`, `outdated`, `verify`, `keygen`, `gc`) |
| `vis cache [--path\|--clear]` | 바이트코드 캐시 조회 또는 삭제 |
| `vis version [--json]` | `vis`/툴체인 버전 출력(JSON은 CI용) |
| `vis plugin check\|run <plugin.wasm>` | WASI 플러그인 검사/실행 |
| `vis lsp --stdio` | 편집기용 Language Server 시작 |
| `vis doctor [--json]` | 환경 정보와 빌드 기능 검사 |

---

## 4. 5분 안에 문법 빠르게 배우기

아래 모든 코드는 완성된 ViScript 프로그램입니다(`test/readme-examples.py`로 자동 검사됨) - `.vis` 파일에 복사해 `vis run`으로 실행하세요.

### 변수(`let`, `var`), 함수와 조건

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

> 함수 본문의 마지막 줄은 자동으로 반환값입니다(`return` 불필요). 들여쓰기는 공백 4개입니다.

### 반복, 목록, 집합 `set`, `map`과 `stream`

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

# stream[T]: 지연 풀 처리(중간 목록 없음)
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

> `0..3`은 `0, 1, 2`입니다. `3`까지 포함하려면 `0..=3`으로 쓰세요.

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

> `class`나 상속은 없습니다. `with`는 옛 레코드를 수정하지 않고 새 레코드를 만듭니다. `match`는 모든 분기를 빠짐없이 다뤄야 합니다.

### 없을 수 있는 값(`T?`)과 오류 처리(`Result`)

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
    print(xs[9]? ?? -1)          # 안전 인덱스는 T?를 반환, 기본값 -1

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

> `/`는 항상 `float`를 반환합니다(`7 / 2 == 3.5`). `//`는 몫을 구합니다(`7 // 2 == 3`). 숫자 변환에는 `int(x)` / `float(x)`를, 문자열에는 `str.parse_int` / `str.parse_float`를 쓰세요.

### 내장 측정 단위와 JSON

```python title="ViScript"
use std/json

type Loan:
    name: str
    amount: int

print(1kb + 1kib)     # 크기: 단위 혼합(예: 1kb + 1h)은 컴파일 오류
print(2h + 30m)       # 기간

let k = Loan(name: "책", amount: 80000)
let text = json.encode(k) else err:
    print("encoding 오류: {err}")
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

### `async`, `spawn`과 채널 `chan`으로 동시성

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

### 파일 안에 테스트 쓰기

```python title="ViScript"
fn add(a: int, b: int) -> int:
    a + b

test fn add_positive():
    assert add(1, 2) == 3

test fn add_negative():
    assert add(-1, -2) == -3
```

`vis test add.vis` 실행:

```text
TAP version 13
1..2
ok 1 - add_positive
ok 2 - add_negative
```

### 초보자용 빠른 주의사항

| 헷갈리기 쉬운 것 | ViScript에서의 올바른 방법 |
|---|---|
| `let` 변수 재할당 | `let`은 불변입니다. 값을 바꾸려면 `var`을 쓰세요 |
| `1 < x < 10` | `1 < x and x < 10`으로 명시적으로 쓰세요 |
| `7 / 2`가 정수 결과 | `/`는 항상 `float`(`3.5`)입니다. 나눗셈 몫은 `//`(`3`)를 쓰세요 |
| 범위를 벗어난 `ds[9]` | 트랩 대신 `T?`를 반환하는 `ds[9]?`나 `ds.get(9)`를 쓰세요 |
| `match` 분기 누락 | 모든 분기를 열거하거나 `_`를 추가해야 합니다 |
| 파일 접근 시 `VS0604` 보고 | `--strict-caps`가 기본으로 켜져 있습니다 - `main`에 `cap[Dir]`를 선언하거나 빠르게 시도할 때 `--no-strict-caps`를 쓰세요 |

### 빠른 참조: ViScript ↔ Python ↔ Rust

| 작업 | ViScript | Python | Rust |
|---|---|---|---|
| 불변 / 가변 변수 | `let x = 1` / `var x = 1` | `x = 1` | `let x = 1;` / `let mut x = 1;` |
| 함수 | `fn f(x: int) -> int:` | `def f(x):` | `fn f(x: i64) -> i64 { }` |
| 조건 | `if` / `elif` / `else:` | 동일 | `if` / `else if` / `else` |
| 반복 | `for i in 0..3:` | `for i in range(3):` | `for i in 0..3 { }` |
| 컬렉션 | `[1, 2]` / `set{1, 2}` / `{"a": 1}` | `[1, 2]` / `{1, 2}` / `{"a": 1}` | `vec![]` / `HashSet` / `HashMap` |
| 데이터 타입 | `type U:` / `enum S:` | `@dataclass` / `Enum` | `struct U` / `enum S` |
| 값 없음과 오류 | `int?`, `None`, `??` / `Result[T, E]`, `?` | `int \| None` / `try/except` | `Option<i64>` / `Result<T, E>` |
| 문자열 포맷 | `"안녕하세요 {name}, {x:.2}"` | `f"안녕하세요 {name}, {x:.2f}"` | `format!("안녕하세요 {name}, {x:.2}")` |

---

## 5. 지원 플랫폼과 표준 라이브러리

| 플랫폼 | 지원 수준 (`v0.8.0`) |
|---|---|
| **Linux `x86_64`** | **Tier 1** - `.tar.gz` 패키지, `visup`, Landlock `--sandbox` |
| **Windows `x86_64`** | **Tier 1** - `.zip` 패키지, `visup.exe`(Landlock 없이 `FsGuard` 경로 기반 권한 검사); `v0.7.0`부터 CSPRNG `crypto.*`는 `ring::rand::SystemRandom` 사용(`windows-csprng` 기능; 구 버전은 `VS0604` 트랩) |
| **macOS `arm64` 및 `x86_64`** | **Tier 1** - `.tar.gz` 패키지, `visup`(Landlock 없음; x86_64 빌드는 Rosetta로 스모크 테스트됨) |
| **WASI (`wasm32-wasip1`)** | 범위 한정 preopen 러너(`vis-host-wasm`) |

**표준 라이브러리 (`API-STD = 461`, 29개 모듈, `v0.8.0`; `v0.7.0` 릴리스는 457로 동결, `ST-975/VD-922`에서 4개 함수 추가; `ST-878/VD-904`에서 `time.monotonic_ns`, `assert_eq`/`assert_ne`/`assert_err`, `bench fn`/`vis bench`, `ST-873/VD-897`에서 `fs.read_raw`/`write_raw`, `proc.run_out`/`run_with_out` + `ProcOut`, Windows CSPRNG, `ST-874/VD-898`에서 `fs.read_lines_stream`, `csv.stream`, `json.decode_lines_stream` 추가):** `std.fs`(read_json/write_json/write_lines, remove_dir/remove_all, `modified`, `copy_all`, `replace`, 실제 `bytes` 타입을 쓰는 `read_raw`/`write_raw` 포함), `std.path`, `std.str`(`parse_int_or`/`parse_float_or`/`parse_bool_or`, 접두/접미 제거, Unicode 스칼라 기반 `slice`, Unicode `is_alphabetic`, `escape_html` 포함), `std.list`(`insert`/`dedup`/`sum_by`/`take_last`/`drop_last`/`repeat`/`split_at`, frequency/group_by/partition, sort_desc/sort_by_desc, reduce, `slice`, `first`/`last`/`stdev`/`count`/`take_while` 포함), `std.map`(insert/invert/filter/get/from_entries 포함), `std.json`(`decode_lines`/`encode_lines` NDJSON 포함), `std.time`(UTC ISO-8601과 커스텀 `format`, 동기 전용 `sleep_ms`, `parse_duration`/`format_duration`, `parse_with`, `weekday`/`add_days`/`parts` 포함), `std.crypto`(SHA-256/SHA-512, HMAC-SHA256/512, `ct_eq`, hex, `random_bytes`/`random_token`/`uuid_v4` 포함; CSPRNG는 Unix `/dev/urandom`, Windows `windows-csprng` 기능의 `ring`, WASI `VS0604` 트랩), `std.hash`(CRC-32 IEEE), `std.net`, `std.http`(HTTP/1.1 keep-alive 및 HTTP/2, TLS, `gzip`, `request`/`post`/`put`/`patch`/`delete`, `HttpResp`, `serve`/`serve_once`/`resp`/`resp_bytes`/`json`, `get_json`/`get_json_timeout` 포함), `std.sqlite`(`as_int`/`as_str`/`as_float`, `row_maps`, `row_map`, `as_bool`, `transaction` 포함), `std.math`(순수 f64/i64; gcd/lcm/is_prime; signum/is_finite; atan/cbrt/tanh; `min_int`/`max_int`/`clamp_int`/`signum_int` 포함), `std.base64`(표준 및 URL-safe), `std.env`(get/has/vars/os/arch/home_dir/temp_dir/get_or/require/parse 포함), `std.io`(eprint/eprintln/is_tty/read_stdin 포함), `std.rand`(seeded/int/float/bool/bytes/uuid/choice/shuffle 포함; 결정적 PRNG이며 CSPRNG 아님), `std.url`(encode/decode/parse/parse_query/build_query/join 포함), `std.csv`(RFC 4180 parse/encode, `column_index`/`column`/`records`/`encode_records`와 커스텀 구분자 parse_with/encode_with 포함), `std.regex`(`regex-lite` 기반 is_valid/is_match/find/find_all/group/replace_first/replace_all/split/captures/captures_all/escape 포함), `std.proc`(외부 프로그램 실행 run/run_with, argv 전용, stdout/stderr/code/ok 맵 반환; `run_with`는 cwd와 env 추가 설정; `run_out`/`run_with_out`은 `ProcOut{code:int, stdout:str, stderr:str}` 레코드 반환; `pid`/`exit` 포함), `std.bytes`(진짜 `bytes` 타입에 대한 len/slice/concat/from_str/from_list/from_hex/to_str/hex/list/starts_with/ends_with/index_of; Python식 `slice`, 엄격 UTF-8 `to_str` 포함), `std.json` 도우미(`get_path/as_str/as_int/as_float/as_bool/as_list/as_map/is_null/pointer/merge_patch`와 타입 지정 `get_path_str/int/bool/float/list/map`, `set_path`/`remove_path`/`set_pointer`/`remove_pointer`, 타입 지정 `pointer_str/int/bool/float` 포함), `std.toml`(부분집합 decode/encode: 표, dotted key, 표 배열, string/number/array/inline table; date/time 미지원), `std.args`(parse/help: spec `long|short:kind=default`, `Json` 트리 반환; `--`, `--k=v`, `-sV`, 짧은 플래그 결합 지원), `std.log`(debug/info/warn/error/with_fields; `VIS_LOG_LEVEL`, `VIS_LOG_FORMAT=text|json` 필터, stderr 기록, 타임스탬프 없음), `std.ini`(평탄 INI `section.key` parse/encode, `;`/`#` 주석, quote와 escape 포함), `std.semver`(is_valid/compare SemVer 2.0.0; `compare`는 build metadata 무시), `std.bit`(비트 연산 7종 `band`/`bor`/`bxor`/`bnot`/`shl`/`shr`/`ushr`), `std.term`(`supports_color`/`paint`/`table`/`width`). 전체 시그니처(`fs.read_lines_stream`/`temp_dir`/`temp_file`, `proc.spawn`, `csv.stream`, `json.decode_lines_stream`, `bytes` 엔디언 함수 12개, `sqlite.transaction`/`as_bool`/`row_map`, `time.monotonic_ns` 포함): `vis doc --std` 또는 [`docs/thu-vien-chuan.md`](docs/thu-vien-chuan.md).

---

## 6. 더 배우기와 문서

- [`CHEAT-SHEET-ViScript.md`](CHEAT-SHEET-ViScript.md) - ViScript ↔ Python ↔ Rust ↔ TS/JS 상세 참조표.
- [`web/server/static/content/examples/`](web/server/static/content/examples/) - 실행 가능한 예제들: `xin-chao.vis`, `var-vong-lap.vis`(var/범위), `ham.vis`, `danh-sach.vis`, `danh-sach-nang-cao.vis`, `don-vi.vis`, `test.vis`, `bao-cao-lop.vis`, `cli-chao.vis`, `csv-join.vis`, `args-log.vis`, `toml-config.vis`, `tsv-report.vis`, `etl-sqlite.vis`, `log-analyzer.vis`, `version-gate.vis`, `bao-cao-so.vis`, `json-cau-hinh.vis`, `chuoi-unicode.vis`, `tong-hop.vis`, `ten-tieng-viet.vis`, `ban-ghi-with.vis`, `enum-match.vis`, `ket-qua-result.vis`, `closure-ham-bac-cao.vis`, `bat-dong-bo-async.vis`, `trait-impl.vis`, `dyn-trait.vis`, `kenh-chan.vis`, `duong-dan.vis`, `chuoi-bao-cao.vis`, `json-sua.vis`, `csv-tong-hop.vis`, `url-truy-van.vis`, `thoi-gian.vis`, `bytes-bam.vis`, `thong-ke.vis`, `mang-echo.vis`, `tep-walk.vis`, `don-thu-muc.vis`, `http-get.vis`, `sqlite-giao-dich.vis`. 작업별 목차: [`web/server/static/content/examples/README.md`](web/server/static/content/examples/README.md).
- [`docs/VISUP.md`](docs/VISUP.md) - `visup` 설치, 버전 전환, 서명 검증, 오프라인 사용 전체 안내.
- [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) - 12개 마이크로 벤치마크에서 ViScript(interp/VM)와 Python 3, Rust 비교 측정 결과와 재현 방법.
- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) - 공개 안정성 계약 `v0.8.0`(2026-12-17 릴리스; SemVer `0.x`).
- [`docs/SPEC.md`](docs/SPEC.md) 및 [`docs/SPEC-lex.md`](docs/SPEC-lex.md) - 어휘, 구문, 타입 시스템, 권한, CLI에 대한 전체 규범 사양.
- [`editors/vscode/README.md`](editors/vscode/README.md) - VS Code 확장 설치와 설정.

---

## 소스에서 빌드

소스 코드 저장소에서 직접 빌드하려면 **Rust `1.100.1`**이 필요합니다 - 저장소가 [`rust-toolchain.toml`](rust-toolchain.toml)로 고정하며, 설치는 <a href="https://rustup.rs" target="_blank" rel="noopener noreferrer">rustup.rs</a>입니다:

```sh
git clone https://github.com/vifast-oss/ViScript.git
cd ViScript
./vis run web/server/static/content/examples/xin-chao.vis
```

Windows에서는 이 항목의 `sh` 명령을 **Git Bash** 또는 **WSL**에서 실행하세요(PowerShell은 `./` sh 스크립트를 직접 이해하지 못합니다).

릴리스 바이너리 패키징(내부 테스트 바이너리 제외):

```sh
./bin/vis-release
```

### 저장소 구조와 기여

- `crates/` - 메인 워크스페이스의 Rust 크레이트 24개(`0.8.0`, 2026-12-17 릴리스), 5계층 DAG 아키텍처, `unsafe` 0개.
- `vis-host-wasm/` - WASI 러너(`wasm32-wasip1`)용 독립 워크스페이스.
- `bin/` - 개발 및 릴리스 도구 모음(`vis`, `vis-dev`, `vis-release`, `vis-targets`, …).
- `docs/`, `web/server/static/content/examples/`, `test/`, `editors/vscode/` - 사양, 예제, 테스트 모음, VS Code 확장.

PR을 보내기 전에 필수 게이트 `./vis-dev gate --fast`를 실행하고 [`CONTRIBUTING.md`](CONTRIBUTING.md)와 [`AGENTS.md`](AGENTS.md)를 읽으세요. README의 ViScript 블록은 GitHub 임시 강조를 위해 ``python title="ViScript"`` fence를 사용하며([`infra/linguist/`](infra/linguist/) 참조), `python3 test/readme-examples.py`로 자동 검사됩니다.

## 라이선스

소스는 이중 라이선스 **MIT OR Apache-2.0**으로 배포됩니다.

[`resources/brand/`](resources/brand/)의 로고, 워드마크, 브랜드 리소스는 위 두 라이선스 범위에 **포함되지 않습니다** - [`TRADEMARKS.md`](TRADEMARKS.md)를 참조하세요.
