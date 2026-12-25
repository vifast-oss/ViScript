<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# `vis` CLI 사용 안내서

[Tiếng Việt](../vi/cli.md) | [English](../en/cli.md) | [日本語](../ja/cli.md) | [简体中文](../zh/cli.md) | **한국어**

본 문서는 자주 사용하는 `vis` 명령을 실제 작업 흐름에 맞추어 설명하는 실무 안내서입니다. 프로젝트 구조(모듈, `test/sem`, 패키지, CI)에 대해서는 [`../xu-ly-du-an.md`](../vi/xu-ly-du-an.md)를 참조하십시오. 규범적이고 완전한 명세는 [`../SPEC.md`](../SPEC.md) §9에 있으며, 본 문서는 예제와 CI 운용 요령을 중심으로 구성합니다.

## 0. 빠른 시작

```sh
vis --version            # vis 0.31.0
vis run chao.vis         # 실행 (기본값: VM + 캐시)
vis check chao.vis       # 구문 및 타입만 검사
vis fmt --check chao.vis # CI: 형식이 이미 올바른지 확인
vis test                 # 가장 가까운 테스트 묶음 실행 (기본값: test/sem); --reporter tap|json|junit으로 형식 선택
vis lint app.vis         # 정적 lint L001..L005 (--json/--format sarif, --allow/--deny, --fix)
vis completion bash      # 셸 완성 스크립트 출력 (bash|zsh|fish|powershell)
```

혼동하기 쉬운 세 가지 규칙은 다음과 같습니다.

- `vis <파일.vis|.vish|.visb>`는 `vis run <파일…>`과 동일합니다.
- `--` 뒤에 오는 모든 인수는 `vis`의 옵션이 아니라 대상 프로그램의 인수입니다.
- 예제는 `sh` 기준입니다. PowerShell에서는 `< 파일` 대신 `Get-Content 파일 |`를, `VAR=…` 대신 `$env:VAR=…`를, `jq`/`sort` 대신 이에 상응하는 PowerShell 명령을 사용하십시오.
- 종료 코드는 다음과 같습니다. `0`은 정상 종료입니다. `1`은 진단 오류(`check`/컴파일러), `main`의 `Result.Err` 반환, 테스트 실패, 또는 `fmt --check`가 수정을 요구하는 경우입니다. `2`는 CLI 사용 오류(구문/타입 오류로 인한 `run` 실패 포함)이며, capability 거부(`VS0604`)도 `2`입니다. `3`은 커널 샌드박스를 강제할 수 없는 경우입니다. `4`는 `--sandbox-check`가 LSM 상태를 읽을 수 없는 경우입니다. `101`은 런타임 트랩입니다. `130`은 REPL에서의 Ctrl-C입니다. 네이티브 `vis run`(feature `http2`)에서는 `SIGINT`/`SIGTERM` 시 `130`/`143`으로 종료하며, `http.serve` 실행 중이면 첫 신호는 그레이스풀 드레인 후 `0`으로 종료하고 두 번째 신호는 즉시 `130`/`143`으로 종료합니다.

## 1. 프로그램 실행

```sh
vis run app.vis
vis run app.vis -- --ten Minh --lan 3   # main(args)는 ["--ten","Minh","--lan","3"]를 받습니다
vis run --interp app.vis                # HIR 인터프리터 엔진 (대조/디버그용)
vis run --no-cache app.vis              # VM(기본값), 캐시 읽기/쓰기 비활성화
vis run -e 'print("hi")'                # 인라인 코드, 캐시 사용 안 함
vis run --stdin < app.vis               # stdin에서 프로그램을 읽음
vis run --time app.vis                  # stderr에 "# time: …" 추가 출력
vis run --profile ho-so.json app.vis    # 런타임 후 한 줄 JSON 프로파일 기록
```

- `--strict-caps`는 기본적으로 활성화되어 있습니다. `--no-strict-caps`는 이를 명시적으로 끕니다(프로그램이 `use pkg/...`를 사용할 때에만 경고가 표시됩니다).
- `--dry`는 capability 목록을 출력한 뒤 종료합니다. `--sandbox-check`는 샌드박스 진단 정보를 출력합니다.
- `--explain-perms`는 실행 시 부여되었거나 차단된 권한에 대한 설명을 출력합니다.
- `--sqlite-debug`는 SQLite 버전 배너와 SQLite의 원문 메시지를 출력합니다(`--explain-perms`와 기능이 중복되지 않습니다).
- `--tap`은 단일 실행에 대해 TAP 13 출력을 생성합니다.
- `VIS_WORKERS`/`--workers`는 worker 수를 선택합니다. `--max-budget`은 실행 단계 예산을 설정합니다(기본값 **40,000,000**; 임계값 초과 시 `VS0510`, 종료 코드 101). `--unlimited-budget`은 의미론적 제한을 해제합니다.
- `VIS_SSRF_GUARD=1`은 SSRF/DNS pinning 가드를 활성화합니다: loopback/private/link-local/unspecified/multicast/CGNAT/문서용 주소(IPv4-mapped IPv6 `::ffff:127.0.0.1` 포함)를 거부하고 DNS 해석 후 승인된 정확한 주소로만 연결합니다; 기본값 꺼짐.
- `--dump-bytecode`는 바이트코드를 출력하고, `--dump-deps`는 의존성 그래프를 출력합니다.
- `--sandbox`는 샌드박스 안에서 실행합니다. `--audit-caps`는 누락된 capability 접근(`cap[Env]`/`cap[Term]` 포함)을 차단하지 않고 기록합니다.
- `--grant <이름>=<값>`은 선언된 capability(`cap[Dir]`/`cap[Net]`/`cap[Proc]`/`cap[Env]`, 예: `--grant e=HOME`)의 root/허용 목록을 **교체**합니다. 새 권한을 추가하지 않으며, 선언되지 않은 이름은 사용법 오류(종료 코드 2)입니다.
- `v0.14.0`에서는 `cap[Env]`/`cap[Term]`이 강제됩니다(`ST-1387`): `env.get/has/get_or/require`는 일치하는 `cap[Env]`가 필요하고(맨 이름 또는 `@ "*"`는 모든 변수 허용, 여러 `@ "NAME"`은 허용 목록), `env.vars`는 허용 목록으로 필터링되며, `std/term.*`와 `io.is_tty`/`io.read_line`/`io.read_stdin`은 `cap[Term]`을 요구합니다. 누락 시 `VS0604`로 trap되며(메시지에는 변수 이름만 표시), `env.parse`, `io.eprint`/`eprintln`, `print`/stdout, `std/log`는 `cap[Term]`이 필요하지 않습니다.
- `--profile <파일>` / `--profile=<파일>`(`v0.14.0`, `ST-1390`): 런타임 후 **한 줄** JSON 프로파일을 기록합니다. 키 순서는 고정: `schema_version`(= 1), `engine`(`vm`/`interp`), `steps`, `elapsed_us`, `exit_code`, `stdout_bytes`, `stderr_bytes`, `functions`(`{name, calls}` 배열; 실제 사용자 함수 호출 수를 세고 이름 바이트순으로 정렬, 모듈/타입 접두사와 `$async` 접미사 제거, 클로저/람다는 `<lambda>`). `--interp`/`--stdin`/`-e`/`--tap`/`--time`/`--sandbox`와 함께 쓸 수 있습니다. `--dry`/`--dump-bytecode`/`--dump-deps`와는 함께 쓸 수 없습니다(종료 코드 2). 플래그 중복·빈 경로·값 누락 ⇒ 종료 코드 2; 런타임 전 오류(로드/파싱/타입 검사/codegen)는 파일을 쓰지 않음; 파일 쓰기 실패 ⇒ stderr + 종료 코드 2; 성공 시 프로그램 stdout/stderr/종료 코드를 바꾸지 않음. `ST-1398`부터: worker(`--workers > 1`)와 async 진입점(`async fn main`) 호출을 `functions`에 합산합니다. 디버거 DAP/커버리지 lcov 미포함.

## 2. 실행 전 검사

```sh
vis check app.vis
vis check --syntax app.vis              # lex/parse만 수행하고 타입 검사는 생략
vis check --no-extern app.vis           # 외부 프로그램 실행 비활성화
vis check --json app.vis                # CI용 단일 압축 JSON 객체 출력
vis check --json --with-help app.vis    # 59개 코드 전체에 cause/fix 추가
vis check --json --with-help --lang en app.vis  # cause/fix를 영어로 출력
vis check --lang en app.vis                     # 진단 문장을 영어로 출력
vis run --lang ja app.vis                       # 런타임 정적 진단 문장을 일본어로 출력
vis check --fix app.vis                 # 기계 판독 가능한 수정 제안(suggestion) 적용
vis fix app.vis                         # `check --fix`의 축약 별칭
vis check --fix --dry-run app.vis       # 나열만 수행; 제안이 남아 있으면 종료 코드 1
vis check --stdin < app.vis
vis check --format sarif app.vis           # SARIF 2.1.0 단일 행 JSON (--stdin도 지원)
vis check --format json app.vis            # --json과 동일 (스키마 v2)
```

기본적으로 `vis check`는 TAP 형식(`ok 1 - <파일>` / `not ok 1 - <파일>` + 진단)을 출력합니다. `--format text|json|sarif`는 출력 형식을 선택합니다: `text`는 TAP 13, `json`은 `--json`과 동일(스키마 v2), `sarif`는 CI/IDE용 **SARIF 2.1.0 단일 행 JSON**입니다(`runs[0].tool.driver.name = "vis"`, `shortDescription`이 있는 `rules`, `ruleId`/`level`/`message`/`locations`와 `suggestion`이 있으면 `fixes`가 있는 `results`). 파일 입력과 `--stdin`(가상 파일 `-`) 모두 지원하며 종료 코드와 `--lang` 동작은 TAP/`--json`과 같습니다. `--format=<값>`도 허용; 알 수 없는 값 또는 중복 `--format`, `--json`과 `--format text|sarif` 조합, JSON 모드가 아닌 곳의 `--with-help`, `--fix`와 `--json`/`--format sarif` 조합은 종료 코드 2(stdout 비어 있음)입니다.

`vis check --json`(스키마 v2)의 형식은 다음과 같습니다.

```json
{"schema_version":2,"ok":false,"files":[{"file":"app.vis","diagnostics":[
  {"code":"VS0412","line":3,"col":11,"severity":"error","message":"…",
   "suggestion":{"title":"Thay `contains` bằng `has`","replacement":"has",
                 "line":3,"col":13,"end_line":3,"end_col":21}}
]}]}
```

`diagnostics[]` 항목에는 선택적으로 `suggestion`이 포함될 수 있습니다. 이는 **기계 판독 가능한** 수정 제안으로, `title`은 표시용 문구이고 `replacement`는 `[line:col, end_line:end_col)` 범위(1-based, 끝은 LSP와 같이 배타적)를 대체합니다. 제안이 없는 진단에는 이 키가 **존재하지 않으며**, 기존 출력의 바이트 동일성은 유지됩니다.

`--json --with-help`는 **59개 코드 전체**에 대해 `cause`/`fix`(원인/해결 방법, `vis explain --long`과 동일한 내용)를 추가합니다. `--lang vi|en|ja|zh|ko`는 **진단 문장**(구조 `MsgId` 45종 + ST-1242 Tier-1 카탈로그 631종)과 `cause`/`fix`의 언어를 선택합니다(59개 코드 전체, 5개 언어 지원). 우선순위는 **`--lang` > `VIS_LANG` > `vis.toml`의 `[diagnostics] lang` > `vi`**입니다. 기본값 `vi`는 기존 출력과 **바이트 동일성**을 유지하며, `VSxxxx` 코드는 변경되지 않습니다. `vis run` 역시 스크립트 파일 근처의 `[diagnostics] lang`을 읽습니다. 해당 코드에 장문 설명이 없으면 키는 생략되며, 해당 옵션을 사용하지 않으면 출력은 바이트 동일하게 유지됩니다.

```json
{"code":"VS0204","line":1,"col":9,"severity":"error","message":"…",
 "cause":"`const A = 1` thiếu kiểu; `const` không suy kiểu từ giá trị.",
 "fix":"Ghi kiểu tường minh: `const A: int = 1` (tương tự `str`, `bool`, `float`)."}
```

`vis check --fix`는 이러한 제안을 **프로그램의 모든 파일**(주 파일 + `use`로 포함된 모듈)에 적용합니다. 각 파일별로 오프셋 순서로 정렬하고, 겹치는 제안은 제외한 뒤 기록하고 다시 검사하여 남은 TAP 결과를 출력합니다. 타입 검사기의 치환 제안 외에도, `--fix`는 진단 `VS0301`이 아직 `use`되지 않은 모듈을 보고하는 경우 `use std/<module>`를 삽입합니다(파일 선두의 `#`/`use` 주석 블록 뒤). 대상 파일은 **NFC/LF** 형식이어야 합니다(스팬 바이트가 정규화된 텍스트를 가리켜야 하며, CRLF/비-NFC인 경우 종료 코드 2로 종료하고 수정하지 않습니다). `--dry-run`은 파일을 기록하지 않으며, 제안이 남아 있으면 종료 코드 1로 종료합니다. `--fix`는 `--json`/`--stdin`/`--format json|sarif`와 함께 사용할 수 없습니다.

`jq`를 사용하여 코드만 추출할 수 있습니다.

```sh
vis check --json app.vis | jq -r '.files[].diagnostics[].code' | sort -u
# 수정 제안이 있는 경우 확인
vis check --json app.vis | jq -r '.files[].diagnostics[] | select(.suggestion)
  | "\(.suggestion.line):\(.suggestion.col) \(.suggestion.title) → \(.suggestion.replacement)"'
```

## 2a. 정적 lint: `vis lint`

```sh
vis lint app.vis                     # text: 파일:행:열, 수준, 규칙 코드 + 메시지
vis lint --json src/                 # 단일 압축 JSON 객체 (schema_version 1)
vis lint --format sarif src/         # CI용 SARIF 2.1.0
vis lint --allow L004 app.vis        # 규칙 비활성화 (L00x 코드/규칙 이름, 또는 `all`)
vis lint --deny unused-var app.vis   # 규칙을 error로 승격
vis lint --fix app.vis               # 안전한 수정 적용 (L001 unused-var → _이름, L003 단일 행 unused-import, L004 trailing-whitespace)
vis lint --lang en app.vis           # 영어 규칙 메시지 출력
```

안정 규칙: `L001 unused-var` (`let`/`var`로 선언되고 사용되지 않는 바인딩 — **`let`/`var`만 검사**, `let`의 구조 분해 포함; 함수/람다 매개변수, `for` 루프 변수, `match`/`if let` 패턴은 검사하지 않음; `_`로 시작하는 이름은 무시), `L002 unreachable-code` (`return`/`break`/`continue`/`panic` 이후 또는 항상 빠져나가는 `if`/`match` 분기 이후의 문장), `L003 unused-import` (사용하지 않는 `use`/`from ... use` 항목; `pub use`/`pub(pkg) use`는 제외), `L004 trailing-whitespace` (행 끝 공백/탭 — `L001`은 `_이름`으로 이름 변경, `L004`는 삭제를 제안하며 `--fix`는 둘 다 수정), `L005 must-use` (순수 호출/메서드의 반환값 무시 — 타입 검사기의 `VS0417` 진단을 그대로 사용하며 별도의 must-use 분석 없음). 구문/타입 오류가 있는 파일은 `VSxxxx` 진단(규칙 `compile`, 수준 `error`)으로 보고되고 HIR 규칙은 실행되지 않습니다.

형식: text는 `파일:행:열: 수준[코드 규칙이름]: 메시지`(기본값 `warning`, `--deny` 시 `error`); `--json`(= `--format json`)은 `schema_version: 1`, `ok`, `files[].diagnostics[]`(`code`, `rule`, `severity`, `line`, `col`, `message`, 있으면 `fix`)를 가진 단일 압축 JSON 객체; `--format sarif`는 단일 행 SARIF 2.1.0(`vis-lint`)입니다. `--allow <규칙>`/`--deny <규칙>`은 `L001`..`L005`, 규칙 이름, `all`을 받으며(쉼표 구분 가능) 반복 시 마지막 것이 우선합니다. `--fix`는 안전한 수정을 적용하고 다시 lint하며 수정 수를 stderr에 출력합니다(`--json`/`--format json|sarif`와 함께 사용 불가).

디렉터리는 `.vis`/`.vish` 파일을 재귀 탐색합니다(숨김 디렉터리, `vendor`, `target`, `node_modules` 제외, 심볼릭 링크는 따르지 않음). 첫 번째 입력 경로 근처의 `vis.toml` 최소 설정:

```toml
[lint]
allow = ["L004"]
deny = ["unused-var"]
```

규칙 우선순위: CLI 플래그가 `[lint]`보다 우선; `--allow`/`--deny` 반복 시 마지막 것이 우선. `--lang`은 메시지 언어를 선택합니다(`--lang` > `VIS_LANG` > `[diagnostics] lang` > `vi`); 규칙 메시지는 베트남어/영어만 있고(다른 언어는 베트남어로 폴백), 컴파일러 진단은 5개 언어를 지원합니다. 종료 코드: `0` 깨끗함, `1` 진단 있음(warning 또는 error, 파일의 구문/타입 오류 포함), `2` CLI 사용 오류, 알 수 없는 규칙, 파일/`vis.toml`을 읽을 수 없음, 또는 `.vis`/`.vish` 파일이 없는 디렉터리.

## 2b. 파일 변경 시 자동 재실행: `vis watch`

```sh
vis watch check app.vis              # 파일 수정 시 vis check를 자동으로 다시 실행
vis watch test test/sem              # 디렉터리도 감시하고 vis test를 다시 실행
vis watch run app.vis -- --ten Minh  # -- 뒤의 인수는 프로그램에 전달
vis watch --poll 100 check app.vis   # 100ms 주기로 스캔 (최소 50ms)
vis watch --once run app.vis         # CI: 한 번만 실행하고 vis run의 종료 코드를 반환
```

watcher는 메타데이터를 스캔하며(추가 의존성 없음), 연속된 변경을 디바운스로 묶은 뒤 다시 실행합니다. watcher 자체의 메시지는 **stderr**로 출력되고, stdout은 자식 프로그램의 출력입니다. `--once`는 반복 루프를 돌지 않으므로 CI나 테스트에 적합합니다. 종료하려면 Ctrl-C를 사용하십시오. `test`는 **디렉터리**를 인수로 받을 수 있으나, `check`/`run`은 **파일**이 필요합니다(디렉터리를 지정하면 종료 코드 2와 함께 명확한 오류를 보고합니다).

## 2c. 단일 파일로 묶기: `vis bundle`

여러 파일로 구성된 프로그램을 **하나의** `.visb` 파일로 묶어 복사 또는 배포할 수 있습니다.

```sh
vis bundle app.vis                      # → app.visb (기본적으로 동일한 이름)
vis bundle                              # vis.toml이 있는 프로젝트: entry를 사용하여 <name>.visb 생성
vis bundle app.vis -o dist/app.visb     # 출력 대상 지정
vis bundle app.vis --force              # 기존 번들 덮어쓰기
vis run dist/app.visb -- --ten Minh     # 소스와 동일하게 실행
vis bundle --verify dist/app.visb       # CI: sha256/형식 검증만 수행, 실행하지 않음
vis bundle --list dist/app.visb         # 각 파일의 `<rel>\t<바이트 수>`를 나열
vis bundle app.vis --lang en            # 로드/타입 검사 진단 언어 지정
```

번들은 전체 모듈 그래프의 **소스**를 포함합니다(`use pkg/...`를 사용하는 경우 `vis.toml` + `vis.lock` + `vendor/<name>@<ver>/…`도 함께 포함하며, 번들 v2는 `VISB` v1 헤더, `PHIEN_BAN=1`, `kind=1`을 사용합니다). 번들을 열 때는 전체 블록의 `sha256`을 검증합니다. 프로그램에 오류가 남아 있는 경우, `-o`가 입력 파일과 같은 경우, 또는 경로가 안전하지 않은 경우(절대 경로, `..`, 이름 중복, Windows 예약 장치명 등)에는 번들 생성이 **거부**됩니다. `.visb` 실행은 `vis run`의 플래그(`--interp`, `--workers`, `--dry`, `--tap`, `--max-budget` 등), `--` 뒤 인수, 현재 작업 디렉터리, stdio를 그대로 유지합니다. 진단 메시지는 임시 경로 대신 `<번들>!<rel>`을 표시합니다. `.visb` 확장자는 `VISB` v1 컨테이너를 의미하며, 현재는 `kind = 1`(소스)을 사용하고 `kind = 2`는 향후 바이트코드용으로 예약되어 있습니다. 번들 생성 시 진단 언어는 `--lang vi|en|ja|zh|ko` > `VIS_LANG` > `vis.toml`의 `[diagnostics] lang` > `vi` 순서로 결정됩니다.

## 3. 테스트 실행

```sh
vis test                         # 가장 가까운 test/sem 실행
vis test test/std                # 특정 디렉터리 지정
vis test --filter cong           # 이름에 "cong"가 포함된 케이스만 실행
vis test --fail-fast             # 첫 실패 후 중단
vis test --list                  # 실행하지 않고 목록만 출력
vis test --json                  # CI용 TAP/JSON 출력
vis test --repeat 3 --shuffle --seed 7
vis test --shard 1/4             # 4대의 머신에 균등 분할
vis test --jobs 4                # 병렬 실행
vis test --slowest 5             # 가장 느린 5개 케이스를 stderr에 출력
vis test --json-out kq.json      # JSON 진단을 파일에 기록 (stdout은 여전히 TAP)
vis test --timeout 2000          # 각 케이스당 2000ms 이하
vis test --reporter junit        # stdout은 JUnit XML (testsuite 1개)
vis test --junit                 # --reporter junit의 별칭
vis test --junit-out kq.xml      # JUnit XML을 파일에 기록 (stdout은 선택된 reporter/TAP 유지)
vis test --update-snapshots      # .snap 갱신/생성 (별칭 --snapshot-update; --list/--jobs > 1 불가)
```

- `vis test`는 `--`나 프로그램 인수를 받지 않습니다. 이 명령은 테스트를 실행하며, `main`을 실행하지 않습니다.
- 픽스처는 `<이름>.vis` + `.out` 쌍으로 구성되며, stdout 바이트를 비교합니다(`.out`의 선두 SPDX 줄은 무시합니다). `<이름>.snap`이 있으면 원본 stdout과 바이트 단위로 정확히 비교하며(SPDX 제거 안 함, 끝 개행 포함) `.snap`이 `.out`보다 우선합니다. `.err`/`.trap`/`.out_prefix`는 기존 동작을 유지하며 `.snap`을 사용하지 않습니다. `.err`는 올바른 코드로 실패해야 함을 요구합니다(`VS05xx` ⇒ 종료 코드 101, 그 외는 2).
- `--update-snapshots`(별칭 `--snapshot-update`): 종료 코드가 일치할 때만 원본 stdout으로 기존 `.snap`을 덮어쓰고, `.out/.snap/.err/.trap/.out_prefix`가 없는 픽스처에는 새 `.snap`을 만듭니다. 심볼릭 링크/테스트 루트 밖 대상은 거부하고 원자적으로 쓰며 `# snapshots: đã ghi N tệp .snap`을 stderr에 출력합니다. `--list` 또는 `--jobs > 1`과 함께 쓸 수 없습니다(종료 코드 2). **제한:** stdout은 비교/기록 전에 UTF-8 lossy로 읽으므로 잘못된 UTF-8 바이트가 치환될 수 있습니다. 바이너리 출력 고정용으로 `.snap`을 쓰지 마십시오.
- **픽스처 훅(`ST-1402`)**: `test fn`이 있는 파일에서 일반 최상위 함수 `fn before_each()`/`fn after_each()`(비`async`, 인자 0개)가 각 테스트를 `before_each` → 테스트 → `after_each` 순서로 감쌉니다. 훅 실패 시 케이스 실패; `--filter`/`--list`는 훅을 실행하지 않음; `test fn`이 없는 픽스처에는 적용되지 않음; `after_each`는 `defer`로 생성되어 테스트 본문의 trap/`panic`でも 실행됩니다. `before_each`의 trap은 여전히 `after_each`를 건너뜁니다.
- `--timeout <ms>`는 `test fn`과 픽스처 모두에 적용됩니다.
- `--filter <키워드>`는 `test fn` 이름 또는 표시 경로로 필터링합니다(대소문자 무시; 공백으로 구분된 여러 단어는 AND이며 각 단어가 이름 또는 경로에 일치).
- `--interp`는 HIR 인터프리터 엔진을 선택합니다(VM이 기본값이며, `--vm`은 제거되었습니다). `--strict-caps`/`--no-strict-caps`는 `vis run`과 동일하게 동작합니다.
- `--json-out <파일>`은 **JSON**을 기록합니다(TAP가 아닙니다). stdout도 JSON으로 받으려면 `--json`을 함께 지정하십시오.
- `--reporter tap|json|junit`은 stdout 형식을 선택합니다(기본 `tap`). `--reporter junit`(또는 별칭 `--junit`)은 **JUnit XML**을 출력하며, `<testsuite name="viscript" tests="N" failures="F" errors="0" skipped="0" time="…">` 아래 각 케이스를 `<testcase name="…" time="…">`(초, 소수 3자리)로 나열하고 실패 케이스에는 `<failure message="…">…</failure>`를 붙입니다. 종료 코드는 0/1/2 그대로입니다. `--junit-out <파일>`/`--junit-out=<파일>`은 같은 XML을 stdout reporter와 별도로 파일에 기록합니다(기본 stdout은 TAP 유지; `--reporter`나 `--json-out`과 조합 가능). `--reporter` 중복/알 수 없는 값, `--junit`과 `--json`, `--reporter junit`과 `--json`, 빈/중복 `--junit-out`, `--junit`/`--junit-out`과 `--list` 조합은 사용법 오류(종료 코드 2)입니다.

## 3b. 성능 측정: `vis bench`

```sh
vis bench                              # 프로젝트/현재 디렉터리의 모든 bench fn
vis bench bench/so_sanh.vis            # 특정 파일/디렉터리
vis bench --filter map_build --json    # bench 이름/경로로 필터링, 기계 판독 가능 출력
vis bench --warmup 2 --iters 1000 --samples 7
vis bench --json-out base.json && vis bench --compare base.json  # median_ns 비교 (delta는 stderr)
vis bench --compare base.json --threshold 10%  # CI 게이트: 10% 초과 회귀 또는 베이스라인 누락 시 exit 1
```

각 `bench fn`은 원본 파일을 대상으로 `vis run --no-cache` 자식 프로세스에서 실행됩니다(따라서 `use ./`, `../`, `vis.lock`, 동일 패키지 내 `pub(pkg)`, `[dev-dependencies]`가 유지됩니다). 측정은 `W`회의 워밍업 이후 `N`회 반복 구간을 `time.monotonic_ns()`로 계측하는 방식으로 수행됩니다.

지원 플래그는 `--interp`, `--strict-caps`/`--no-strict-caps`, `--cap <spec>`, `--filter <키워드>`(대소문자 무시; 공백으로 구분된 여러 단어는 bench 이름/파일 경로에 대해 AND), `--list`, `--json`, `--json-out <path>`, `--compare <baseline.json>`(stderr에 median_ns delta 출력, stdout/exit 불변), `--threshold <pct>`(`--compare` 필요, `10`/`10%` 허용; median_ns가 임계값을 넘거나 베이스라인 누락·bench 실패 시 stderr 요약 후 exit 1, stdout 불변), `--warmup <N>`(기본값 2), `--iters <N>`(생략 시 표본당 약 50ms가 되도록 자동 보정), `--samples <N>`(기본값 5, 범위 1..=10000)입니다.

stdout 표 형식은 다음과 같습니다.

`bench <이름> (<파일>): iters=<n> samples=<s> min=… median=… p95=… max=… mean=…`

종료 코드는 `0`(성공), `1`(bench 트랩/오류 발생), `2`(사용 오류 또는 경로를 찾을 수 없음)입니다.

## 4. 코드 포맷

```sh
vis fmt app.vis                  # 포맷 결과를 출력
vis fmt --write app.vis          # 파일을 덮어씀
vis fmt --check app.vis          # CI: 0 정상, 1 수정 필요, 2 구문 오류
vis fmt --check --stat src/      # 파일 수 요약 출력
vis fmt --check --diff app.vis   # diff 확인 (--diff는 --check와 함께만 사용)
vis fmt --check --json src/      # 기계 판독 형식: {ok, files:[…]}
vis fmt --check --list src/      # 수정이 필요한 파일만 출력
vis fmt --indent-report src/     # 파일별 들여쓰기 보고서
vis fmt --stdin --mode command < app.vish
vis fmt --check --normalize-use src/    # use/from/pub use 정규화/병합 (옵트인)
vis fmt --line-width 80 --write src/    # 쉼표/파이프에서 긴 줄 줄바꿈 (옵트인, 멱등)
vis fmt --lang en app.vis               # 구문 오류 문장을 영어로 출력
```

기본 포맷 규칙은 NFC 정규화, CRLF→LF 변환, 탭→공백 4칸, 행 끝 공백 제거, 파일 끝 개행 정확히 1개입니다. `--lang vi|en|ja|zh|ko`(또는 `VIS_LANG`, `vis.toml`의 `[diagnostics] lang`)는 `fmt` 오류의 구문 진단 문장을 인자가 있는 `MsgId`/카탈로그 템플릿으로 번역합니다(text, `--json`, `--stdin` 모두 해당, ST-1294). 카탈로그 템플릿이 없는 렉서 진단은 선택된 언어의 코드북 짧은 문장을 사용합니다. 우선순위는 `--lang` > `VIS_LANG` > `vis.toml` > `vi`이며, 기본값 `vi`는 바이트 동일성을 유지합니다.

`--normalize-space`(옵트인)는 식 주변 공백을 추가로 정규화합니다. 지정하지 않으면 기존 공백을 유지합니다. `--normalize-use`(옵트인)는 `use`/`from`/`pub use`/`pub from`/`pub(pkg) use`/`pub(pkg) from` 목록을 정렬·중복 제거·병합합니다(가시성 경계 유지, 내부 주석이 있는 노드 유지, 주석/빈 줄을 가로질러 병합하지 않음). `pub ( pkg )`는 기본적으로 `pub(pkg)`로 정규화됩니다. `pub(test)`는 `v0.7.0`에서 제거되었으며, 파서는 `VS0201`을 보고합니다. `--line-width <N>`(옵트인, `ST-1405`, `N`은 `20..=1000`)은 괄호 안 쉼표 뒤 또는 `|>`/`.`/`?.` 앞에서 긴 줄을 줄바꿈하며 블록+괄호 깊이로 들여쓰기합니다(토큰/주석을 자르지 않고 무손실·멱등). 스크립트에만 적용되며 `.vish`는 그대로이고 `--stdin --mode command`와 함께 쓰면 종료 코드 2입니다.

## 5. `##` 주석으로부터 API 문서 생성

```sh
vis doc src/                    # 디렉터리 전체에 대한 Markdown 생성
vis doc src/ --format json      # 기계 판독 형식
vis doc src/ --format html      # 자체 포함 HTML 페이지 생성 (브라우저로 열람)
vis doc src/ --format html --out site/   # 정적 페이지 묶음 생성: index.html + 파일별 페이지
vis doc --std                   # 502개 std/<module> 함수 참조 (모듈별 분류)
vis doc --std --module http     # 단일 모듈만 출력 (http, str, time 등)
vis doc --std --methods         # 99개 핵심 메서드 목록 (리시버별 분류)
vis doc --std --methods --module list # 하나의 리시버 그룹만 (list, map, str, Error, *…)
vis doc --std --search path.join  # 이름 또는 시그니처로 필터링 (대소문자 무시)
vis doc --std --lang en         # 5개 언어 md/html 제목 출력 (vi|en|ja|zh|ko)
vis doc --std --format html --out api/   # 소스 코드 없이 정적 HTML API 문서 생성
vis doc src/ --public-only      # 공개 항목만 출력
vis doc src/ --lang en          # 파싱 진단 언어 지정
```

`##` 주석은 파일 최상위 항목에 연결됩니다. `vis doc`는 단일 파일과 디렉터리 재귀 탐색을 모두 지원합니다. `--format html`은 HTML을 이스케이프하고(`&lt;`, `&amp;` 등), 앵커 목차와 내부 `use ./` 링크를 포함하며, 인라인 CSS만 사용하는 자체 포함 문서를 생성합니다(외부 JS/자산 없음). `--public-only`는 세 가지 형식 모두에 적용됩니다. `md`/`json` 출력은 바이트 동일성을 유지합니다.

`--out <디렉터리>`(HTML 전용)는 `index.html`과 파일별 페이지(`<slug>.html`)를 기록하며, 상대 링크를 사용하고 재실행 시 덮어씁니다. 단일 파일 입력의 경우 `index.html`을 기록합니다. `<path>`와 함께 `--search <키워드>`를 쓰면 소스 문서 항목을 필터링합니다(대소문자 무시; 공백으로 구분된 여러 단어는 경로·시그니처·`##` 주석에 대해 AND). 디렉터리에서는 일치 항목이 없는 파일을 제외합니다.

`--std --methods`(`--std`와만 사용 가능)는 `builtin_method::METHODS` + `SHOW_UNIVERSAL`에서 99개 핵심 메서드를 출력합니다(md/json/html; JSON은 `groups`/`group_count`, `--search` AND 지원). `--module <receiver>`는 하나의 리시버 그룹만 남깁니다(대소문자 무시; `*`는 범용 `show` 그룹; 알 수 없는 리시버는 종료 코드 2). `--std`는 **단일 `FUNCS` 테이블**로부터 참조 페이지를 생성합니다(이름 + 시그니처, 35개 모듈별 분류; 호출은 `use std/<module>` + `<module>.<fn>`). 이 경우 `<path>`는 필요하지 않습니다. `--module <이름>`은 하나의 모듈만 남기도록 필터링하며, 알 수 없는 이름이면 종료 코드 2로 종료합니다. `--search <키워드>`는 전체 이름 또는 시그니처로 추가 필터링(대소문자 무시, 공백으로 구분된 여러 단어는 AND)하며 `--module`과 함께 사용할 수 있습니다. 일치 항목이 없으면 `0`개 함수 / `0`개 모듈(md/json/html은 유효), `--std`와 `<path>` 없이 또는 빈 키워드로 사용하면 종료 코드 2입니다. `md`/`json`/`html` 형식과 `--out`(`index.html` 생성) 동작은 위와 동일합니다. `--std`의 `md`/`html` 제목과 레이블은 `--lang` > `VIS_LANG` > `vi`를 따릅니다(5개 언어 지원). JSON은 언어 중립이며 5개 언어 모두 동일합니다.

`vis doc`의 파싱 진단은 `--lang` > `VIS_LANG` > `vis.toml`의 `[diagnostics] lang` > `vi` 순서로 번역됩니다. 소스 문서 골격 및 HTML UI 문구(예: `Mục lục`)는 베트남어로 유지됩니다.

## 6. REPL

```sh
vis repl                    # 텍스트 인터페이스
vis repl --lang en          # VSxxxx 진단을 영어로 출력
vis repl --format viterm    # Viterm 인터페이스
:type 1 + 2
:doc str.split             # 시그니처 출력: str.split(str, str) -> list[str]
:doc map.entries           # 메서드도 조회 가능: map.entries(map[K, V]) -> list[tuple[K, V]]
:doc list.                 # 리시버 `list`의 모든 멤버 목록 (std/메서드/세션)
:doc Diem.x                # 세션 레코드 필드 / enum 변형 (예: :doc Mau.Do)
:env                       # 세션의 이름과 정적 타입 목록 출력
:load vd.vis               # 파일 전체를 하나의 원자적 블록으로 제출
:help        # 별칭 :h
:reset
:quit        # 별칭 :q
```

숨은 별칭으로 `:q`/`:h`/`:d`/`:t`(`:quit`/`:help`/`:doc`/`:type`에 대응)가 제공됩니다. 각 입력 줄은 `=> <값> : <타입>` 형식으로 출력됩니다. 여러 줄 블록은 빈 줄에서 제출됩니다. `:load <파일>`에서 대상 파일이 없으면 stderr에만 보고하고 세션 상태는 유지합니다(종료 시 종료 코드 0).

`--format viterm`은 stdout에 `hello`/`text`/`diag`/`bye` 프레임을 출력합니다. `vis repl:` 오류는 여전히 평문으로 stderr에 출력됩니다. `--lang vi|en|ja|zh|ko`(또는 `VIS_LANG`, `vis.toml`의 `[diagnostics] lang`)는 `MsgId`가 있는 `VSxxxx` 진단 문장을 번역합니다(text 및 `diag` 프레임 모두). 우선순위는 `--lang` > `VIS_LANG` > `vis.toml` > `vi`입니다. 세션 명령(`:help` 등)과 usage 문구는 베트남어로 유지됩니다. TTY에서는 명령 기록을 `$VIS_HOME/repl-history`(기본 `$HOME/.vis/repl-history`, 새 파일 권한 `0600`)에 추가하고 다음 세션에서 불러옵니다(`ST-1412`). `--history <파일>`로 다른 파일을 지정하고 `--no-history`로 비활성화하며, 파이프/비 TTY에서는 기록하지 않습니다.

REPL은 로드 + 타입 검사 + 실행이 모두 성공한 경우에만 상태를 커밋합니다. 따라서 오류가 발생해도 기존 변수는 손실되지 않습니다. 파일 수준 상태는 턴을 넘어 유지되며 `if`/`for`/식/함수 호출 내부의 변경도 포함됩니다. `let`/`var` 초기화식은 다시 실행되지 않습니다. `:load <파일>`은 파일 전체를 같은 세션의 단일 원자적 블록으로 적재합니다(타입/런타임 오류가 있어도 기존 바인딩은 유지되고 실패한 턴의 변경은 커밋되지 않음). `fn main`은 일반 함수일 뿐 매 턴 자동 실행되지 않습니다(필요하면 `main()`을 직접 호출). REPL에서 최상위 `await`가 동작하며 이전 턴에서 만든 태스크도 await할 수 있습니다(ST-1372). `:doc <이름>`은 세션 내 선언(함수, 레코드, enum, alias/newtype, 상수, trait, `Type.method` impl/trait 메서드, `Type.field` 필드, `Enum.Variant` 변형, `--이름`/`...rest: T`를 유지하는 `extern cmd` 선언)을 먼저 조회한 뒤 std/메서드/현재 builtin(`panic`만 해당) 시그니처로 넘어가며, 세션을 벗어나지 않습니다. `:doc std.<module>` / `:doc std.<module>.<fn>`은 `:doc <module>[.]` / `:doc <module>.<fn>`의 별칭입니다(예: `:doc std.str`은 `str.*` 목록, `:doc std.str.split`은 시그니처 표시). `:doc <receiver>.`(예: `:doc list.`, `:doc Diem.`)는 일치하는 모든 멤버(7개 시간 타입에서는 `:doc Instant.`/`:doc PlainDate.`/`:doc timezone.` 등으로 대응하는 `std/time` 시그니처가 포함된 method sugar도 나열 — `ST-1406`; `:doc Instant.epoch_ms`/`:doc PlainDate.add_days`도 별칭을 조회 — `ST-1413`)(`std/<receiver>.*` 함수, 범용 `show`의 `*.`를 포함한 코어 `METHODS`, 레코드 필드, enum 변형(필드 없음/있음), 세션 impl/trait 메서드)를 전체 레이블 기준으로 중복 제거해 바이트 순으로 나열하며, `:doc std.`는 34개 표준 모듈을 `std.<module>  std/<module> (N hàm)` 형식으로 표시합니다. 알 수 없는 리시버는 기존처럼 오류를 냅니다.

TTY 환경에서 **Tab**은 `:` 명령(`:type`, `:doc`, `:env`, `:load`, `:reset`, `:help`, `:quit`), `:load` 경로, `:doc` 인자(std/builtin/method 이름과 세션 내 선언/메서드/필드/변형, `str.upp`/`Diem.to`/`Diem.x`/`Mau.Do`처럼 점 뒤 포함), 타입 문맥으로부터의 record/enum/변수 필드, 세션 이름을 완성합니다. 후보가 여러 개이면 짧은 목록을 stderr에 출력하며(stdout과 섞이지 않음), 들여쓰기 위치에서의 Tab은 여전히 공백 4칸을 삽입합니다.

`ST-1399`부터 `use`/`from … use` 문은 다른 선언처럼 세션 prefix에 유지되어 다음 턴에서도 모듈을 사용할 수 있습니다. 구문·타입·런타임 진단은 텍스트 출력과 `viterm` `diag` 프레임 모두에서 실제 `file:line:column` 위치(가상 파일 `-`)를 갖습니다. `:doc <module>`(예: `:doc time`)은 `std.` 접두사 없이도 표준 모듈 멤버를 나열합니다.

> **참고:** 다음 입력 이후에도 세션의 **파일 수준 환경**은 복원됩니다. 따라서 함수/루프 내부의 변경(`inc()`, `for …: c = c + 1`, `xs.push(v)` 등)은 다음 입력에서도 유지됩니다. 반면 `let`/`var` 초기화식은 다시 실행되지 않으므로 부수 효과가 반복되지 않습니다. `:reset`은 입력 접두사와 세션 환경을 모두 초기화합니다.

## 7. 패키지와 의존성

```sh
vis add mypkg@^1.0.0
vis add github:user/repo@v0.2.0
vis add mylib --path ../mylib
vis remove mypkg
vis sync [--locked|--frozen|--offline] [--dry-run] [--verify-store]
vis update [mypkg] [--dry-run]
vis pkg vendor
vis pkg list --json
vis pkg tree --json
vis pkg outdated
vis pkg verify
vis pkg pack -o mypkg.tar.gz
vis pkg pack --dry-run         # 해시만 계산하여 출력하고 파일은 기록하지 않음
vis pkg publish --registry ./registry
vis pkg keygen -o keys
vis pkg gc --dry-run --root .
```

- `vis.toml`은 유일한 진실 공급원(source of truth)입니다(`visup`를 위한 `[toolchain].vis` 포함). `vis.lock` v4(TOML)는 MVS 다중 메이저 버전을 고정하며 `archive_sha256`/`tree_sha256`를 기록합니다. 전역 저장소는 `$VIS_HOME/store/pkg/`입니다.
- `vis add`/`remove`/`update`는 `vis.toml` + `vis.lock`을 원자적으로 갱신합니다. `--registry <dir|url>` 및 `--registry-key`로 소스를 선택할 수 있습니다. `vis sync --locked/--frozen`은 lock을 엄격하게 검사합니다.
- `add`/`remove`/`update`는 `--dry-run`을 지원합니다(메모리 내에서 해석하고 계획만 출력하며, `vis.toml`/`vis.lock`/store는 기록하지 않습니다. 다만 `sync`/`lock`과 마찬가지로 네트워크를 읽거나 `$VIS_HOME/cache/`를 기록할 수는 있습니다). `--verify-store`는 `vis sync`(동기화 후 모든 패키지를 심층 검증하며, store 변조 시 `VS0707`) 또는 `vis pkg verify`에서만 사용합니다. `sync --dry-run --verify-store` 조합은 명시적으로 거부됩니다.
- 모든 패키지 관련 오류는 `vis pkg: …`/`vis add: …` 형식으로 출력되며 종료 코드 2를 반환합니다(로딩 시 발생하는 `VS07xx`는 예외).
- HTTPS registry는 Ed25519 키(`--registry-key`, `VIS_PKG_KEYS`, `VIS_REGISTRY_KEY` 또는 `[trust].keys`)를 요구합니다. `--allow-unsigned-local`은 로컬 디렉터리/loopback registry에 대해서만 서명 요구를 면제합니다.

## 8. WASI 플러그인

```sh
vis plugin check plugin.wasm --cap-dir ./data=rw
vis plugin run plugin.wasm add int:2 int:3 --cap-dir ./data=ro
```

- ABI **v1/v2/v3** 지원(`VIS_PLUGIN_ABI_V3 = 3`, V1/V2 하위 호환): 플러그인은 `vis_plugin_abi_v1`/`v2`/`v3` 중 정확히 하나의 marker를 export하고, `abi` 모드에서 해당 handshake `VIS_PLUGIN_ABI_V1=1`/`V2=2`/`V3=3`을 반환하며, manifest에 `abi=1|2|3`을 선언해야 합니다. 세 계층이 모두 일치해야 하며 불일치, marker 누락/중복, 알 수 없는 ABI는 `VS0501`입니다.
- `vis plugin check`는 `plugin:`, `abi: <1|2|3>`, `runtime:`, 함수 목록, `cap yêu cầu:`를 출력하며, v3 manifest에서는 `timeout_ms:`, `memory_max:`, `fuel:` 키가 선언된 경우 함께 출력합니다.
- Manifest ABI v3 추가 키(`abi=3`일 때만 유효, v1/v2 manifest에 v3 키를 쓰면 `VS0501`): `timeout_ms`는 `1..=120000`(기본 20000; runner가 각 `call`의 실제 제한 시간을 강제하며 초과 시 자식 프로세스를 kill하고 `VS0501`), `memory_max`는 `1..=4294967296` 바이트(wasm section 5 memory 최소/최대 페이지 정적 검사 + 런타임별 **동적 강제**: wasmtime `-W max-memory-size`, Python `Store.set_limits`, Node `--wasm-max-mem-pages`), `fuel`은 `1..=1000000000000`(wasmtime CLI/Python wasmtime에서 동적 강제; Node처럼 강제할 수 없는 런타임은 제한을 무시하지 않고 **fail-closed** `VS0501` — `ST-1401`). 알 수 없거나 중복/범위를 벗어난 키, `ok`/`module=`/`abi=` 누락은 `VS0501`입니다.
- Manifest `cap=<Kind>;ro|rw`(또는 `read`/`write`)는 `Kind` ∈ `Dir|File|Net|Proc|Env|Term`만 허용하며 알 수 없거나 중복된 종류, 알 수 없는 권한은 `VS0501`입니다. **한계/비목표:** bytes streaming은 아직 없고, WASI sandbox는 계속 `cap[Dir]`만 부여하며 net/proc/env/term/sqlite를 제공하지 않습니다.
- 값 형식은 `int:5`, `str:abc`, `bool:true`, `float:1.5`, `bytes:<hex>`, `unit`입니다. 접두사가 없으면 `str`로 해석됩니다.
- `--cap-dir`은 `/cap0`, `/cap1` … 위치에 `cap[Dir]`를 부여합니다. 기본 모드는 `ro`입니다.
- `--strict-caps`/`--sandbox` 환경에서는 파일을 읽기 전에 동적 플러그인이 강제로 비활성화됩니다(`VS0604`).
- `--lang vi|en|ja|zh|ko`(또는 `VIS_LANG`/wasm 파일 근처의 `[diagnostics] lang`)는 플러그인 로드/호출 오류 문장을 해당 `VSxxxx` 코드의 코드북 짧은 문장으로 번역합니다.

## 9. 캐시, 진단, 버전, 프로젝트 생성, LSP, 셸 완성

```sh
vis cache --path
vis cache --clear
vis doctor            # vis/os/arch/sqlite/features
vis doctor --json
vis version --json
vis new ung-dung --template bin   # bin|lib|cli|http|etl
vis init [--lib|--bin]
vis lsp --stdio                   # 편집기용 Language Server
vis completion bash               # bash|zsh|fish|powershell
```

`vis doctor`는 환경 변수, 파일, 네트워크를 읽지 않으며, CI에 적합한 결정적(deterministic) 출력을 제공합니다.

`vis new --template`는 즉시 실행 가능한 5가지 스캐폴드를 제공합니다(`vis check`/`vis test`가 통과하며, 각 스캐폴드는 `vis.toml`, `.gitignore`, `README.md`, `tests/smoke.vis`를 포함합니다).

- `bin`: `src/main.vis` hello 예제
- `lib`: `src/lib.vis` 퍼사드(`pub use ./greet`) + `src/greet.vis`
- `cli`: `std/args` + `proc.exit`를 사용하여 실제 종료 코드를 반환
- `http`: `http.serve_once` + `http.resp`, 포트는 argv에서 받음(`vis run -- 8080` 후 `curl -i http://127.0.0.1:8080/health`)
- `etl`: stdin을 읽어 합계/평균을 계산

`vis init [--lib|--bin]`은 현재 디렉터리에 `vis.toml` + `.gitignore`를 생성합니다(기존 소스 코드를 덮어쓰지 않습니다).

`vis lsp --stdio`는 편집기 연동을 위한 Language Server를 시작합니다. stdio에서 JSON-RPC 2.0 Language Server를 실행하며(`Content-Length` 프레임, `initialize`/`shutdown`/`exit` 수명 주기, 문서/워크스페이스 메서드, 로컬 모듈의 `textDocument/documentLink`, `publishDiagnostics`), 완성/빠른 수정은 `additionalTextEdits`로 `use std/<module>`을 자동 삽입합니다(중복 없음, 공용 `goi_y` 헬퍼 — `ST-1374`). 전체 규격은 [`lsp-jsonrpc.md`](../vi/lsp-jsonrpc.md)(베트남어 정본)를 참고하십시오.

`vis completion <bash|zsh|fish|powershell>`는 해당 셸용 완성 스크립트를 stdout에 출력합니다.

## 10. 오류 코드 조회

```sh
vis explain VS0412
vis explain --long VS0301         # 원인 + 해결 방법 추가 (자주 발생하는 코드)
vis explain --search chia         # 키워드로 코드 검색 (5개 언어 대상)
vis explain VS0412 --lang en
vis explain VS0412 --lang all     # vi + en + ja + zh + ko를 동시에 출력
vis explain --list --json
```

- 59개 코드에 대해 vi/en/ja/zh/ko 문장이 제공됩니다. `--lang vi|en|ja|zh|ko`는 `explain`뿐 아니라 `check`/`run` 진단에도 적용됩니다. 단, `--lang all`은 `vis explain`에서만 사용할 수 있습니다.
- `VIS_LANG=vi|en|ja|zh|ko`는 `vis explain`, `check`/`run`의 진단 문장, `vis check --json --with-help`의 `cause`/`fix`에 대한 **기본 언어**를 설정합니다. `--lang`이 환경 변수보다 우선하며, 잘못된 값은 무시됩니다. 환경 변수/플래그가 없으면 현재 디렉터리 또는 첫 번째 대상 파일 근처의 `vis.toml`에 있는 `[diagnostics] lang`이 사용됩니다.
- `check`/`run`/`repl`/`bundle`/`doc`의 `message`는 구조 `MsgId` 45종 + ST-1242 Tier-1 카탈로그 631종에 대해 선택된 언어로 출력됩니다. `vis fmt`도 ST-1294부터 `FmtError`의 `msg_id`/`args`를 통해 5개 언어 카탈로그의 상세 문장을 사용하며(카탈로그 템플릿이 없는 렉서 진단은 코드북 짧은 문장), 제안 제목(`suggestion.title`/`--fix --dry-run`)도 `--lang`을 따릅니다(ST-1254). 식별자나 인수가 없는 변형은 비베트남어에서 코드북의 짧은 문장으로 폴백하며, `vi`는 원문을 유지합니다.
- `--lang all`을 단일 코드에 적용하면 5줄을 출력하고, `--list`와 함께 사용하면 `# vi`/`# en`/`# ja`/`# zh`/`# ko` 다섯 블록으로 나눕니다. `--json`은 `all`을 지원하지 않습니다(단일 행 기계 판독 계약 유지).
- `--long`(단일 코드 대상, `--list`와 병용 불가)은 선택된 언어로 **원인**/**해결 방법**을 추가 출력합니다. `--json`에서는 `cause`/`fix` 필드가 추가됩니다. 현재 코드북의 59개 코드 전체에 장문 설명이 제공됩니다(`vis explain --list` 기준의 동적 개수). 코드북에 없는 코드는 사용 오류이며 종료 코드 2를 반환합니다.
- `--search <키워드>`는 59개 코드를 **코드, 짧은 설명 또는 `--long`의 원인/수정 문장** 기준으로 5개 언어 전체에서 대소문자 구분 없이 검색합니다(공백으로 구분된 여러 단어는 AND). 일치 항목이 없으면 아무것도 출력하지 않고 종료 코드 **0**을 반환합니다(`--json`의 경우 `{"codes":[]}`). `--lang all`과 함께 사용하면 다섯 블록으로 나뉩니다. 코드/`--list`/`--long`과는 함께 사용할 수 없습니다(종료 코드 2).
- 프로그램 진단(`vis check`/`vis run`/`vis repl`/`vis bundle`/`vis doc`)은 구조 `MsgId` 45종 + Tier-1 카탈로그 631종에 대해 `--lang`/`VIS_LANG`/`[diagnostics] lang`을 따릅니다. `vis fmt`도 `FmtError`의 `msg_id`/`args`를 통해 5개 언어 카탈로그의 상세 문장을 사용합니다(ST-1294; 카탈로그 템플릿이 없는 렉서 진단은 짧은 문장). 템플릿/인수가 없으면 비베트남어에서는 코드북의 짧은 문장으로 폴백하고 `vi`는 원문을 유지합니다. 적용 범위는 [`../chan-doan-da-ngu.md`](../vi/chan-doan-da-ngu.md)를 참조하십시오.

## 11. 종료 코드

| 코드 | 의미 |
|---:|---|
| `0` | 정상 종료 |
| `1` | 진단 오류(`check`/컴파일러), `main`의 `Err` 반환, 테스트 실패, 또는 `fmt --check`가 수정을 요구하는 경우 |
| `2` | CLI 사용 오류, 구문/타입 오류로 인한 `run` 실패, capability 거부(`VS0604`) |
| `3` | 커널 샌드박스를 강제할 수 없음 |
| `4` | `--sandbox-check`가 LSM 상태를 읽을 수 없음 |
| `101` | 런타임 트랩(`VS05xx`) |
| `130` | REPL에서 Ctrl-C |

## 12. 최소 CI 예제

```sh
set -eu
vis fmt --check src/
vis check --json app.vis > check.json || { cat check.json; exit 1; }
vis test --json --fail-fast --jobs 4
```

위 블록은 `sh`(Linux/macOS/Git Bash) 기준입니다. PowerShell에서는 `$ErrorActionPreference = "Stop"`을 설정한 뒤 동일한 세 개의 `vis` 명령을 실행하십시오.

GitHub Actions에서는 `install.sh`/`install.ps1`로 `vis`를 설치한 뒤(설치 방법은 [`../getting-started.md`](guide/getting-started.md) 참조) 위 세 명령을 그대로 실행하면 됩니다. CI 머신에 `cargo`가 설치되어 있을 필요는 없습니다.

## 13. 빠른 참조

- 규범적 CLI 명세: [`../SPEC.md`](../SPEC.md) §9 (단일 파일 번들: §9.2b)
- 여러 파일을 `.visb`로 묶기: [`../xu-ly-du-an.md`](../vi/xu-ly-du-an.md) §8
- 설치/`visup`: [`../VISUP.md`](../VISUP.md)
- 종료 코드/ABI 호환성 계약: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)
