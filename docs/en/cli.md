<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# `vis` Command-Line Interface Reference

[Tiếng Việt](../vi/cli.md) · **English** · [日本語](../ja/cli.md) · [简体中文](../zh/cli.md) · [한국어](../ko/cli.md)

This document is the practical reference manual for the `vis` command-line interface in ViScript v0.23.0. It describes the command surface, commonly used options, and operational conventions for local use and continuous integration. For project structure (modules, tests, packages, and CI layout), see [Project handling](../vi/xu-ly-du-an.md). For the normative language and CLI specification, see [SPEC.md](../SPEC.md), §9.

## 1. Scope and conventions

### 1.1 Quick orientation

```sh
vis --version             # vis 0.23.0
vis run hello.vis         # execute (VM by default, with cache)
vis check hello.vis       # parse and type-check only
vis fmt --check hello.vis # CI: verify formatting
vis test                  # run the nearest test suite (default: test/sem); --reporter tap|json|junit
vis lint hello.vis        # static lint L001..L005 (--json/--format sarif, --allow/--deny, --fix)
vis completion bash       # print shell completion script (bash|zsh|fish|powershell)
```

### 1.2 General conventions

- `vis <file.vis|file.vish|file.visb>` is equivalent to `vis run <file...>`.
- Every argument after `--` is passed to the target program; it is not interpreted as a `vis` option.
- Examples use POSIX shell syntax. On PowerShell, replace `< file` with `Get-Content file |`, `VAR=...` with `$env:VAR=...`, and Unix utilities such as `jq` or `sort` with PowerShell equivalents.
- Exit codes: `0` indicates success; `1` indicates diagnostics (`check`/compiler), `main` returning `Result.Err`, a failing test, or `fmt --check` reporting required changes; `2` indicates incorrect CLI usage (including syntax/type errors encountered by `run`; a denied capability such as `VS0604` is also exit code `2`); `3` indicates that kernel sandbox enforcement could not be applied; `4` indicates that `--sandbox-check` could not read LSM state; `101` indicates a runtime trap; `130` indicates Ctrl-C in the REPL. For native `vis run` (feature `http2`), `SIGINT`/`SIGTERM` exit with `130`/`143`; when an `http.serve` is active, the first signal triggers graceful drain and exits `0`, while a second signal exits immediately with `130`/`143`.

### 1.3 Workspace-level options

For `run`, `check`, `test`, `bench`, `fmt`, `doc`, and `bundle`, the following workspace-oriented options are accepted after the command: `-p`/`--package <name>`, `--offline`, `--locked`, and `--frozen`.

## 2. Program execution (`vis run`)

```sh
vis run app.vis
vis run app.vis -- --name Minh --count 3   # main(args) receives ["--name","Minh","--count","3"]
vis run --interp app.vis                   # HIR interpreter engine (for comparison/debugging)
vis run --no-cache app.vis                 # VM (default), without reading/writing cache
vis run -e 'print("hi")'                   # inline source, not cached
vis run --stdin < app.vis                  # read program source from stdin
vis run --time app.vis                     # append "# time: ..." to stderr
vis run --profile report.json app.vis      # write a one-line JSON profile after runtime
```

### 2.1 Execution and capability options

- `--strict-caps` is enabled by default. `--no-strict-caps` disables strict capability enforcement explicitly (a warning is emitted only when the program uses `use pkg/...`).
- `--dry` prints the capability set and exits.
- `--sandbox-check` prints sandbox diagnostics.
- `--explain-perms` prints an explanation of granted and denied permissions for the run.
- `--sqlite-debug` prints the SQLite version banner and raw SQLite messages (separate from `--explain-perms`).
- `--tap` emits TAP 13 for a single run.
- `VIS_WORKERS` or `--workers` selects the worker count. `--max-budget` sets the execution-step budget (default: **40,000,000**; exceeding it yields `VS0510`, exit code `101`). `--unlimited-budget` disables the semantic budget limit.
- `VIS_SSRF_GUARD=1` enables the SSRF/DNS-pinning guard: it rejects loopback/private/link-local/unspecified/multicast/CGNAT/documentation addresses (including IPv4-mapped IPv6 such as `::ffff:127.0.0.1`), checks after DNS resolution and connects to the exact approved address; off by default.
- `--dump-bytecode` prints bytecode. `--dump-deps` prints the dependency graph.
- `--sandbox` runs inside the sandbox. `--audit-caps` records missing-capability accesses without blocking them.
- `--grant <name>=<value>` **replaces the root/allowlist** of a declared capability (including `cap[Dir]`, `cap[Net]`, `cap[Proc]`, and `cap[Env]`, e.g. `--grant e=HOME`) — it does not add new permissions, and an undeclared name is a usage error (exit 2).
- Since `v0.14.0`, `cap[Env]`/`cap[Term]` are enforced (`ST-1387`): `env.get/has/get_or/require` require a matching `cap[Env]` (bare or `@ "*"` allows every variable; multiple `@ "NAME"` form an allowlist); `env.vars` filters by allowlist; `std/term.*` plus `io.is_tty`/`io.read_line`/`io.read_stdin` require `cap[Term]`; a missing capability traps with `VS0604` (naming only the variable). `env.parse`, `io.eprint`/`eprintln`, `print`/stdout, and `std/log` do not require `cap[Term]`.
- `--profile <file>` / `--profile=<file>` (since `v0.14.0`, `ST-1390`): writes a **one-line** JSON profile after runtime with fixed key order `schema_version` (= 1), `engine` (`vm`/`interp`), `steps`, `elapsed_us`, `exit_code`, `stdout_bytes`, `stderr_bytes`, `functions` (array of `{name, calls}` counting real user-function calls, sorted by name bytes; module/type prefixes and `$async` suffix stripped, closures/lambdas as `<lambda>`). Allowed with `--interp`, `--stdin`, `-e`, `--tap`, `--time`, `--sandbox`; **not** with `--dry`/`--dump-bytecode`/`--dump-deps` (exit 2); repeated flags, empty path or missing value ⇒ exit 2; errors before runtime (load/parse/tyck/codegen) write no file; write failure ⇒ stderr + exit 2; on success program stdout/stderr/exit are unchanged. Since `ST-1398`: aggregates worker calls (`--workers > 1`) and async entries (`async fn main`) into `functions`; debugger DAP/coverage lcov not included.

## 3. Static checking (`vis check`, `vis fix`)

```sh
vis check app.vis
vis check --syntax app.vis                 # lex/parse only, skip type checking
vis check --no-extern app.vis              # disable external-program checks
vis check --json app.vis                   # one compact JSON object for CI
vis check --json --with-help app.vis       # include cause/fix for all 59 codes
vis check --json --with-help --lang en app.vis
vis check --lang en app.vis                # English diagnostic text
vis run --lang ja app.vis                  # Japanese static diagnostic text
vis check --fix app.vis                    # apply machine-readable suggestions
vis fix app.vis                            # short alias for `check --fix`
vis check --fix --dry-run app.vis          # list only; exit 1 if suggestions remain
vis check --stdin < app.vis
vis check --format sarif app.vis           # SARIF 2.1.0 single-line JSON (also with --stdin)
vis check --format json app.vis            # equivalent to --json (schema v2)
```

### 3.1 Output contract

By default, `vis check` prints TAP (`ok 1 - <file>` / `not ok 1 - <file>` followed by diagnostics). `--format text|json|sarif` chooses the output format: `text` is TAP 13, `json` is equivalent to `--json` (schema v2), and `sarif` emits **SARIF 2.1.0 as a single line of JSON** (`runs[0].tool.driver.name = "vis"`, `rules` with `shortDescription`, `results` with `ruleId`/`level`/`message`/`locations`, and `fixes` when a diagnostic has a `suggestion`) for CI/IDE consumption; it works for file inputs and `--stdin` (virtual file `-`) and keeps the same exit codes and `--lang` behavior as TAP/`--json`. `--format=<value>` is equivalent; an unknown value or repeated `--format`, `--json` combined with `--format text|sarif`, `--with-help` outside JSON mode, and `--fix` combined with `--json`/`--format sarif` all exit with code 2 (empty stdout).

`vis check --json` (schema v2) has the following shape:

```json
{"schema_version":2,"ok":false,"files":[{"file":"app.vis","diagnostics":[
  {"code":"VS0412","line":3,"col":11,"severity":"error","message":"…",
   "suggestion":{"title":"Replace `contains` with `has`","replacement":"has",
                 "line":3,"col":13,"end_line":3,"end_col":21}}
]}]}
```

`diagnostics[]` may include an optional `suggestion` object. A suggestion is machine-readable: `title` is the human-facing label, and `replacement` is applied to the half-open span `[line:col, end_line:end_col)` (1-based, exclusive end, as in LSP). Diagnostics without a suggestion omit the key, preserving legacy byte output.

`--json --with-help` adds `cause` and `fix` fields (cause and remediation) for all 59 diagnostic codes, with content aligned with `vis explain --long`. The `--lang vi|en|ja|zh|ko` option selects the language for diagnostic messages (45 structural `MsgId` templates plus the 631-entry Tier-1 catalog from ST-1242 are localized; variants without a localized template in a non-Vietnamese language fall back to the short catalog sentence for that code, while `vi` preserves the original message) and for `cause`/`fix` (all 59 codes across all five languages). Precedence is: `--lang` > `VIS_LANG` > `[diagnostics] lang` in `vis.toml` > `vi`. The default `vi` output remains byte-identical; `VSxxxx` codes do not change. `vis run` also reads `[diagnostics] lang` from the nearest `vis.toml` relative to the script. The keys are absent when a code has no long description; without the flag, output remains byte-identical.

Example:

```json
{"code":"VS0204","line":1,"col":9,"severity":"error","message":"…",
 "cause":"`const A = 1` is missing a type; `const` does not infer from the value.",
 "fix":"Write an explicit type: `const A: int = 1` (similarly for `str`, `bool`, `float`)."}
```

To extract codes with `jq`:

```sh
vis check --json app.vis | jq -r '.files[].diagnostics[].code' | sort -u
# inspect suggestions (when present)
vis check --json app.vis | jq -r '.files[].diagnostics[] | select(.suggestion)
  | "\(.suggestion.line):\(.suggestion.col) \(.suggestion.title) → \(.suggestion.replacement)"'
```

### 3.2 Automatic fixes

`vis check --fix` applies suggestions across every file in the program graph (the entry file plus modules reached via `use`). Suggestions are sorted by offset, overlapping suggestions are skipped, files are rewritten, and the program is checked again to print remaining diagnostics. In addition to type-checker replacement suggestions, `--fix` can insert `use std/<module>` when a `VS0301` diagnostic reports a missing module import (after the leading `#`/`use` comment block at the top of the file). Files must be in NFC/LF form because spans point into normalized text; CRLF or non-NFC input causes exit code `2` and no edits are performed. `--dry-run` does not write files and exits with code `1` if suggestions remain. `--fix` cannot be combined with `--json`, `--stdin`, or `--format json|sarif`.

### 3.3 Static linting (`vis lint`)

```sh
vis lint app.vis                     # text: file:line:col, level, rule code + message
vis lint --json src/                 # one compact JSON object (schema_version 1)
vis lint --format sarif src/         # SARIF 2.1.0 for CI
vis lint --allow L004 app.vis        # disable a rule (L00x code/rule name, or `all`)
vis lint --deny unused-var app.vis   # promote a rule to error
vis lint --fix app.vis               # apply safe fixes (L001 unused-var → _name, L003 single-line unused-import, L004 trailing-whitespace)
vis lint --lang en app.vis           # English rule messages
```

Stable rules: `L001 unused-var` (unused binding introduced by `let`/`var` — **only** `let`/`var`, including destructuring in `let`; function/lambda parameters, `for` loop variables, and `match`/`if let` patterns are not checked; names starting with `_` are ignored), `L002 unreachable-code` (a statement after `return`/`break`/`continue`/`panic` or after an `if`/`match` whose branches always exit), `L003 unused-import` (unused `use`/`from ... use` item; `pub use`/`pub(pkg) use` is skipped), `L004 trailing-whitespace` (spaces/tabs at end of line — `L001` suggests renaming to `_name`, `L004` suggests deleting; `--fix` fixes both), `L005 must-use` (ignored return value of a pure call/method — taken directly from the type checker's `VS0417` diagnostic, with no separate must-use analysis). Files with syntax/type errors are reported as `VSxxxx` diagnostics (rule `compile`, level `error`) and HIR rules are not run.

Formats: text is `file:line:col: level[code name-rule]: message` (`warning` by default, `error` with `--deny`); `--json` (= `--format json`) is one compact JSON object with `schema_version: 1`, `ok`, and `files[].diagnostics[]` (`code`, `rule`, `severity`, `line`, `col`, `message`, and `fix` when present); `--format sarif` emits one-line SARIF 2.1.0 (`vis-lint`). `--allow <rule>` / `--deny <rule>` accept `L001`..`L005`, rule names, or `all` (comma-separated lists are accepted); repeated flags use last-wins. `--fix` applies safe edits and re-lints, printing the fixed count to stderr; it cannot be combined with `--json` or `--format json|sarif`.

Directories are traversed recursively for `.vis`/`.vish` files (hidden directories, `vendor`, `target`, and `node_modules` are skipped; symlinks are not followed). Minimal configuration in `vis.toml` near the first input path:

```toml
[lint]
allow = ["L004"]
deny = ["unused-var"]
```

Rule precedence: CLI flags override `[lint]`; repeated `--allow`/`--deny` uses last-wins. `--lang` selects the message language (`--lang` > `VIS_LANG` > `[diagnostics] lang` > `vi`); rule messages exist in Vietnamese and English (other languages fall back to Vietnamese), while compiler diagnostics cover all five languages. Exit codes: `0` clean, `1` any diagnostic (warning or error, including syntax/type errors in a file), `2` invalid CLI usage, unknown rule, unreadable file/`vis.toml`, or a directory with no `.vis`/`.vish` files.

## 4. Automatic re-execution (`vis watch`)

```sh
vis watch check app.vis               # re-run `vis check` when the file changes
vis watch test test/sem               # watch a directory and re-run `vis test`
vis watch run app.vis -- --name Minh  # arguments after -- are passed to the program
vis watch --poll 100 check app.vis    # scan every 100 ms (minimum: 50)
vis watch --once run app.vis          # CI: run once and return the child exit code
```

The watcher polls metadata (no additional dependency), debounces bursts of changes, and then reruns the selected command. Watcher status messages are written to **stderr**; stdout belongs to the child command. `--once` disables the loop and is suitable for CI or scripted checks. Press Ctrl-C to stop. The `test` subcommand accepts a **directory**; `check` and `run` require a **file** (a directory produces exit code `2` with an explicit message).

## 5. Single-file bundling (`vis bundle`)

A multi-file program can be packaged into a single `.visb` file for copying or distribution:

```sh
vis bundle app.vis                         # → app.visb (default name)
vis bundle                                 # in a project with vis.toml: use entry, emit <name>.visb
vis bundle app.vis -o dist/app.visb       # choose destination
vis bundle app.vis --force                 # overwrite an existing bundle
vis run dist/app.visb -- --name Minh       # run like the source program
vis bundle --verify dist/app.visb         # CI: verify sha256/format, do not run
vis bundle --list dist/app.visb           # list `<rel>\t<byte count>` for each file
vis bundle app.vis --lang en               # localize load/type-check diagnostics
```

A bundle contains the **source** of the entire module graph. When the program uses `use pkg/...`, the bundle also includes `vis.toml`, `vis.lock`, and `vendor/<name>@<ver>/...` (bundle v2 with `VISB` v1 header, `PHIEN_BAN=1`, `kind=1`). The full payload is verified by SHA-256 when opened. Bundling is rejected when the program contains errors, when `-o` points to an input file, or when a path is unsafe (absolute, contains `..`, duplicates a name, or uses a Windows device name). Running a `.visb` preserves the normal `vis run` options (`--interp`, `--workers`, `--dry`, `--tap`, `--max-budget`, etc.), arguments after `--`, working directory, and stdio; diagnostics report `<bundle>!<rel>` instead of a temporary path. The `.visb` suffix is a `VISB` v1 container: `kind = 1` denotes source, and `kind = 2` is reserved for future bytecode bundles. Bundle-time diagnostics are localized according to `--lang vi|en|ja|zh|ko` > `VIS_LANG` > `[diagnostics] lang` in `vis.toml` > `vi`.

## 6. Testing (`vis test`)

```sh
vis test                          # nearest test/sem suite
vis test test/std                 # specific directory
vis test --filter cong            # only cases whose name contains "cong"
vis test --fail-fast              # stop after the first failing case
vis test --list                   # list without executing
vis test --json                   # TAP/JSON for CI
vis test --repeat 3 --shuffle --seed 7
vis test --shard 1/4              # split evenly across 4 workers/machines
vis test --jobs 4                 # run in parallel
vis test --slowest 5              # print the 5 slowest cases to stderr
vis test --json-out result.json   # write diagnostic JSON to a file (stdout remains TAP)
vis test --timeout 2000           # each case must finish within 2000 ms
vis test --reporter junit         # stdout is JUnit XML (one testsuite)
vis test --junit                  # alias for --reporter junit
vis test --junit-out result.xml   # write JUnit XML to a file (stdout stays on the selected/TAP reporter)
vis test --update-snapshots       # update/create .snap (alias --snapshot-update; not with --list/--jobs > 1)
```

### 6.1 Test behavior

- `vis test` does **not** accept `--` or program arguments; it executes tests, not `main`.
- Fixture pairs `<name>.vis` + `.out` compare stdout byte-for-byte (the leading SPDX line in `.out` is ignored). If `<name>.snap` exists it is compared against raw stdout byte-for-byte (SPDX is **not** stripped, trailing newline counts) and `.snap` takes precedence over `.out`; `.err`/`.trap`/`.out_prefix` keep their old behavior and do not use `.snap`. A `.err` file requires failure with the expected code (`VS05xx` => exit `101`, otherwise `2`).
- `--update-snapshots` (alias `--snapshot-update`): overwrites an existing `.snap` with raw stdout only when the exit code matches, or creates a new `.snap` for a fixture with no `.out/.snap/.err/.trap/.out_prefix`; refuses symlinks/outside the test root, writes atomically, reports `# snapshots: đã ghi N tệp .snap` on stderr, and cannot be combined with `--list` or `--jobs > 1` (exit `2`). **Limitation:** stdout is decoded as UTF-8 lossy before snapshot compare/write, so invalid UTF-8 bytes may be replaced — do not use `.snap` for raw binary output.
- **Fixture hooks (`ST-1402`, `ST-1426`)**: in a file containing `test fn`, ordinary top-level `fn before_each()`/`fn after_each()` functions (non-`async`, called with zero arguments) run around each test in the order `before_each` → test → `after_each`; a failing hook fails the case; `--filter`/`--list` never execute hooks; fixtures without `test fn` are unaffected; `after_each` is emitted as `defer after_each()` so it still runs when the test body traps/`panic`s; a trap in `before_each` still skips `after_each`.
- `--timeout <ms>` applies to both `test fn` cases and fixtures.
- `--filter <keyword>` filters by test fn name or display path: case-insensitive; whitespace-separated words are ANDed (each word matches the name or path).
- `--interp` selects the HIR interpreter engine (the VM is the default; `--vm` has been removed). `--strict-caps` / `--no-strict-caps` behave as in `vis run`.
- `--json-out <file>` writes **JSON** (not TAP). Add `--json` if stdout should also be JSON.
- `--reporter tap|json|junit` selects the stdout format (default `tap`). `--reporter junit` (or the alias `--junit`) prints **JUnit XML** containing one `<testsuite name="viscript" tests="N" failures="F" errors="0" skipped="0" time="...">`, one `<testcase name="..." time="...">` per case (seconds, 3 decimal places), and `<failure message="...">...</failure>` for failing cases; exit codes remain 0/1/2. `--junit-out <file>`/`--junit-out=<file>` writes the same XML to a file independently of the stdout reporter (stdout remains TAP by default; it can be combined with `--reporter` or `--json-out`). Repeated/unknown `--reporter`, `--junit` with `--json` or `--reporter junit` with `--json`, empty/repeated `--junit-out`, and `--junit`/`--junit-out` with `--list` are usage errors (exit 2).

## 7. Micro-benchmarking (`vis bench`)

```sh
vis bench                                 # all bench fn cases in the project/current directory
vis bench bench/compare.vis               # specific file or directory
vis bench --filter map_build --json       # filter by bench name/path, machine-readable output
vis bench --warmup 2 --iters 1000 --samples 7
vis bench --json-out base.json && vis bench --compare base.json  # compare median_ns (delta to stderr)
vis bench --compare base.json --threshold 10%  # CI gate: >10% regression or missing baseline => exit 1
```

Each `bench fn` runs in a child `vis run --no-cache` process on the original source file (preserving `use ./`, `../`, `vis.lock`, `pub(pkg)` within the same package, and `[dev-dependencies]`). Timing is measured with `time.monotonic_ns()` around `N` iterations after `W` warmup iterations. Supported options include `--interp`, `--strict-caps` / `--no-strict-caps`, `--cap <spec>`, `--filter <keyword>` (case-insensitive; whitespace-separated words are ANDed across bench names and file paths), `--list`, `--json`, `--json-out <path>`, `--compare <baseline.json>` (prints median_ns delta to stderr without changing stdout/exit), `--threshold <pct>` (requires `--compare`; accepts `10` or `10%`; exits 1 with a stderr summary when median_ns regresses past the threshold, a baseline entry is missing, or a benchmark fails; stdout is unchanged), `--warmup <N>` (default: `2`), `--iters <N>` (if omitted, the harness calibrates toward approximately 50 ms per sample), and `--samples <N>` (default: `5`, range `1..=10000`). Standard output uses the form `bench <name> (<file>): iters=<n> samples=<s> min=... median=... p95=... max=... mean=...`. Exit code `0` indicates success, `1` indicates a benchmark trap or error, and `2` indicates incorrect usage or a missing path.

## 8. Source formatting (`vis fmt`)

```sh
vis fmt app.vis                       # print formatted source
vis fmt --write app.vis               # rewrite in place
vis fmt --check app.vis               # CI: 0 correct, 1 needs formatting, 2 syntax error
vis fmt --check --stat src/           # summary count
vis fmt --check --diff app.vis        # show diff (--diff requires --check)
vis fmt --check --json src/           # machine-readable: {ok, files:[...]}
vis fmt --check --list src/           # print only files that need formatting
vis fmt --indent-report src/          # per-file indentation report
vis fmt --stdin --mode command < app.vish
vis fmt --check --normalize-use src/  # normalize/group use/from/pub use (opt-in)
vis fmt --line-width 80 --write src/  # wrap long lines at commas/pipes (opt-in, idempotent)
vis fmt --lang en app.vis             # localize syntax-error diagnostics
```

### 8.1 Formatting behavior

Default normalization includes NFC normalization, CRLF-to-LF conversion, tab-to-four-spaces conversion, trailing-whitespace removal, and exactly one final newline. `--lang vi|en|ja|zh|ko` (or `VIS_LANG`, or `[diagnostics] lang` in `vis.toml`) localizes syntax diagnostics emitted by formatting errors (text, `--json`, and `--stdin` modes) through `MsgId`/catalog templates with arguments (ST-1294); lexer diagnostics without a catalog template use the localized short catalog sentence. Precedence is `--lang` > `VIS_LANG` > `vis.toml` > `vi`; the default `vi` output remains byte-identical.

`--normalize-space` is opt-in and additionally normalizes expression spacing; without it, spacing is preserved. `--normalize-use` is opt-in and sorts/deduplicates/groups `use`/`from`/`pub use`/`pub from`/`pub(pkg) use`/`pub(pkg) from` lists (visibility boundaries are preserved, nodes containing internal comments are preserved, and grouping does not cross comments or blank lines). `pub ( pkg )` is normalized to `pub(pkg)` by default. `pub(test)` was removed in `v0.7.0` (the parser reports `VS0201`). `--line-width <N>` (opt-in, `ST-1405`, `N` in `20..=1000`) wraps long lines at commas inside brackets or before `|>`/`.`/`?.`, indenting by block + bracket depth without splitting tokens/comments; it is lossless and idempotent and applies to scripts only (`.vish` is unchanged; `--stdin --mode command` with this flag exits 2).

## 9. API documentation (`vis doc`)

```sh
vis doc src/                          # Markdown for a directory
vis doc src/ --format json            # machine-readable
vis doc src/ --format html            # self-contained HTML page
vis doc src/ --format html --out site/    # static page set: index.html + one page per file
vis doc --std                         # reference for 502 std/<module> functions (grouped by module)
vis doc --std --module http           # one module only (http, str, time, ...)
vis doc --std --methods               # list 99 core methods (grouped by receiver)
vis doc --std --methods --module list # only one receiver group (list, map, str, Error, *...)
vis doc --std --search path.join      # filter by name or signature (case-insensitive)
vis doc --std --lang en               # localized md/html headings (vi|en|ja|zh|ko)
vis doc --std --format html --out api/    # static HTML API reference, no source path required
vis doc src/ --public-only            # public surface only
vis doc src/ --lang en                # localize parse diagnostics
```

`##` comments attach to file-level items. `vis doc` supports a single file and recursive directory traversal. HTML output escapes markup (`&lt;`, `&amp;`, etc.), includes an anchor table of contents and internal `use ./` links, and uses inline CSS; it contains no JavaScript and no external assets. `--public-only` applies to all three formats. Markdown and JSON output remain byte-stable. `--out <dir>` (HTML only) writes `index.html` plus one page per source file (`<slug>.html`) with relative links; repeated runs overwrite the output; for a single input file it writes `index.html`. With `<path>`, `--search <keyword>` filters source items (case-insensitive; whitespace-separated words are ANDed across path, signature, and `##` comments); directories drop files with no matching items.

`--std --methods` (only valid with `--std`) outputs the 99 core methods from `builtin_method::METHODS` + `SHOW_UNIVERSAL` (md/json/html; JSON uses `groups`/`group_count`; `--search` AND works); `--module <receiver>` restricts output to one receiver group (case-insensitive; `*` is the universal `show` group; an unknown receiver exits `2`). `--std` generates a reference page from the single `FUNCS` table (name and signature, grouped into 35 modules; use `use std/<module>` and `<module>.<fn>`) and does not require a `<path>`. `--module <name>` restricts output to one module (an unknown name yields exit code `2`); `--search <keyword>` further filters by full name or signature (case-insensitive; whitespace-separated words are ANDed) and may be combined with `--module`; no match yields `0` functions / `0` modules (md/json/html remain valid); using it without `--std` or `<path>`, or with an empty keyword, exits `2`. `md`, `json`, and `html` formats are supported, and `--out` writes `index.html`. For `--std`, `md`/`html` headings and labels follow `--lang` > `VIS_LANG` > `vi` (all five languages); JSON is language-neutral and identical across all five. Parse diagnostics for `vis doc` follow `--lang` > `VIS_LANG` > `[diagnostics] lang` in `vis.toml` > `vi`. Source-document scaffolding and fixed HTML UI labels remain in Vietnamese.

## 10. Interactive REPL (`vis repl`)

```sh
vis repl                      # text interface
vis repl --lang en            # localize VSxxxx diagnostics to English
vis repl --format viterm      # Viterm interface
:type 1 + 2
:doc str.split                # print signature: str.split(str, str) -> list[str]
:doc map.entries              # method form: map.entries(map[K, V]) -> list[tuple[K, V]]
:doc list.                    # list every member of receiver `list` (std/method/session)
:doc Diem.x                   # session record field / enum variant (e.g. :doc Mau.Do)
:env                          # list names and static types in the session
:load example.vis             # submit a whole file as one atomic block
:help        # alias :h
:reset
:quit        # alias :q
```

Hidden aliases: `:q`/`:h`/`:d`/`:t` (for `:quit`/`:help`/`:doc`/`:type`). Each line prints `=> <value> : <type>`; a multi-line block is submitted on an empty line. A missing file passed to `:load <file>` reports to stderr and leaves the session intact (exit code `0` on exit).

`--format viterm` prints `hello`/`text`/`diag`/`bye` frames to stdout; `vis repl:` errors still go to stderr as plain text. `--lang vi|en|ja|zh|ko` (or `VIS_LANG`, or `[diagnostics] lang` in `vis.toml`) localizes `VSxxxx` diagnostic messages that have a message template (for both plain text and `diag` frames). Precedence is `--lang` > `VIS_LANG` > `vis.toml` > `vi`; session commands (such as `:help`) and usage text remain in Vietnamese. On a TTY, command history is appended to `$VIS_HOME/repl-history` (default `$HOME/.vis/repl-history`, new file mode `0600`) and loaded on the next session (`ST-1412`); `--history <file>` selects another file, `--no-history` disables it, and pipes/non-TTY sessions do not write history.

The REPL commits state only when loading, type checking, and execution all succeed; an error does not discard previously defined bindings. Top-level state persists across turns, including mutations inside `if`/`for`/expressions/function calls; `let`/`var` initializers are not re-executed. `:load <file>` loads a whole file as one atomic block in the same session (type or runtime errors keep existing bindings intact and mutations from the failing turn are not committed). `fn main` is just an ordinary function and is not run automatically each turn (call `main()` manually if desired); top-level `await` works in the REPL, including tasks created in a previous turn (ST-1372). `:doc <name>` looks up session declarations (functions, records, enums, aliases/newtypes, constants, traits, `Type.method` impl/trait methods, `Type.field` fields, `Enum.Variant` variants, and `extern cmd` declarations with `--named`/`...rest: T` parameters) first, then standard-library functions, methods, and the currently available builtin (`panic`), without leaving the session. `:doc std.<module>` / `:doc std.<module>.<fn>` is an alias for `:doc <module>[.]` / `:doc <module>.<fn>` (e.g. `:doc std.str` lists `str.*`, `:doc std.str.split` shows its signature). `:doc <receiver>.` (e.g. `:doc list.`, `:doc Diem.`) lists all matching members (for the seven time types, `:doc Instant.`/`:doc PlainDate.`/`:doc timezone.`… also lists method-sugar aliases with their `std/time` signatures — `ST-1406`; `:doc Instant.epoch_ms`/`:doc PlainDate.add_days` resolve aliases too — `ST-1413`): `std/<receiver>.*` functions, core `METHODS` (including `*.` for universal `show`), record fields, enum variants (unit or with fields), and session impl/trait methods; `:doc std.` lists all 34 standard modules as `std.<module>  std/<module> (N hàm)`; deduplicated by full label and sorted by byte, with unknown receivers reporting the usual error. On a TTY, Tab completes `:` commands (`:type`, `:doc`, `:env`, `:load`, `:reset`, `:help`, `:quit`), paths for `:load`, `:doc` arguments (stdlib/builtin/method names and session declarations/methods/fields/variants, including after a dot such as `str.upp`/`Diem.to`/`Diem.x`/`Mau.Do`), and record/enum/variable field or name candidates derived from type context and session state. Multiple candidates are listed briefly on stderr (without contaminating stdout); Tab at an indentation position still inserts four spaces.

Since `ST-1399`, `use`/`from … use` statements are kept in the session prefix like other declarations, so imported modules remain usable on later turns; syntax, type, and runtime diagnostics carry real `file:line:column` positions (virtual file `-`) in both text output and `viterm` `diag` frames. `:doc <module>` (e.g. `:doc time`) lists standard module members without the `std.` prefix. After each successful turn, the REPL restores the session's top-level environment, so mutations performed inside functions, loops, or `if` branches (`inc()`, `for ...: c = c + 1`, `xs.push(v)`) persist across turns. `let`/`var` initializers are not re-executed, so side effects are not repeated. `:reset` clears both the accumulated prefix and the session environment.

## 11. Package and dependency management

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
vis pkg pack --dry-run         # compute hash and print; do not write file
vis pkg publish --registry ./registry
vis pkg keygen -o keys
vis pkg gc --dry-run --root .
```

### 11.1 Package model and operational notes

- `vis.toml` is the sole source of truth (including `[toolchain].vis` for `visup`). `vis.lock` v4 is a TOML file that pins multi-major MVS selections and records `archive_sha256`/`tree_sha256`. The global store is located at `$VIS_HOME/store/pkg/`.
- `vis add`, `vis remove`, and `vis update` update `vis.toml` and `vis.lock` atomically. `--registry <dir|url>` and `--registry-key` select the source; `vis sync --locked/--frozen` enforces strict lock consistency.
- `add`, `remove`, and `update` support `--dry-run` (resolve in memory, print the plan, and do not write `vis.toml`, `vis.lock`, or the store; network reads and `$VIS_HOME/cache/` writes may still occur, as with `sync`/`lock`).
- `--verify-store` is valid only with `vis sync` (deep-verify every package after synchronization; `VS0707` if the store was modified) or with `vis pkg verify`. `sync --dry-run --verify-store` is rejected explicitly.
- Package errors are printed as `vis pkg: ...` / `vis add: ...` and exit with code `2` (except `VS07xx` during loading).
- HTTPS registries require an Ed25519 key (`--registry-key`, `VIS_PKG_KEYS`, `VIS_REGISTRY_KEY`, or `[trust].keys`). `--allow-unsigned-local` relaxes this requirement only for local-directory or loopback registries.

## 12. WASI plugin execution (`vis plugin`)

```sh
vis plugin check plugin.wasm --cap-dir ./data=rw
vis plugin run plugin.wasm add int:2 int:3 --cap-dir ./data=ro
```

- Supports ABI **v1/v2/v3** (`VIS_PLUGIN_ABI_V3 = 3`, backward-compatible with V1/V2): a plugin exports exactly one marker `vis_plugin_abi_v1`/`v2`/`v3`, returns the matching handshake `VIS_PLUGIN_ABI_V1=1`/`V2=2`/`V3=3` in `abi` mode, and declares `abi=1|2|3` in its manifest; all three layers must match. A mismatch, missing/duplicate marker, or unknown ABI yields `VS0501`.
- `vis plugin check` prints `plugin:`, `abi: <1|2|3>`, `runtime:`, the function list, and `cap yêu cầu:`; for a v3 manifest it also prints `timeout_ms:`, `memory_max:`, and `fuel:` when those keys are present.
- Manifest ABI v3 adds optional keys (valid only with `abi=3`; using v3 keys in a v1/v2 manifest yields `VS0501`): `timeout_ms` in `1..=120000` (default 20000; the runner enforces the deadline for each `call`, killing the child and reporting `VS0501` on timeout), `memory_max` in `1..=4294967296` bytes (static check of wasm section 5 memory min/max pages plus **dynamic enforcement** per runtime: wasmtime `-W max-memory-size`, Python `Store.set_limits`, Node `--wasm-max-mem-pages`), and `fuel` in `1..=1000000000000` (dynamically enforced on wasmtime CLI/Python wasmtime; runtimes that cannot enforce it such as Node **fail closed** with `VS0501` instead of ignoring the limit — `ST-1401`). Unknown/duplicate/out-of-range keys or a missing `ok`/`module=`/`abi=` yield `VS0501`.
- Plugin manifest `cap=<Kind>;ro|rw` (or `read`/`write`) accepts only `Kind` in `Dir|File|Net|Proc|Env|Term`; unknown or duplicate kinds or unknown permissions yield `VS0501`. **Limits/non-goals:** bytes streaming is not implemented; the WASI sandbox still grants only `cap[Dir]` (no net/proc/env/term/sqlite).
- Value encodings: `int:5`, `str:abc`, `bool:true`, `float:1.5`, `bytes:<hex>`, `unit`. An unprefixed value is interpreted as `str`.
- `--cap-dir` grants `cap[Dir]` at `/cap0`, `/cap1`, etc.; the default mode is `ro`.
- `--strict-caps` / `--sandbox` hard-disable dynamic plugins (`VS0604`) before reading the file.
- `--lang vi|en|ja|zh|ko` (or `VIS_LANG` / `[diagnostics] lang` near the `.wasm` file) localizes plugin load/call errors through the short catalog sentence of the corresponding `VSxxxx` code.

## 13. Cache, environment diagnostics, versioning, and scaffolding

```sh
vis cache --path
vis cache --clear
vis doctor            # vis/os/arch/sqlite/features
vis doctor --json
vis version --json
vis new my-app --template bin   # bin|lib|cli|http|etl
vis init [--lib|--bin]
vis lsp --stdio                 # Language Server for editor integration
```

- `vis cache --path` prints the bytecode cache directory. `vis cache --clear` removes cache files (`*.vbc` / `*.vbc.tmp`).
- `vis doctor` does not read environment-specific project files, the network, or unrelated filesystem state; its output is deterministic and suitable for CI.
- `vis new --template` provides five runnable scaffolds (`vis check` / `vis test` pass immediately; each includes `vis.toml`, `.gitignore`, `README.md`, and `tests/smoke.vis`):
  - `bin`: `src/main.vis` "hello" program.
  - `lib`: `src/lib.vis` facade with `pub use ./greet` plus `src/greet.vis`.
  - `cli`: uses `std/args` and `proc.exit` for a real exit code.
  - `http`: uses `http.serve_once` and `http.resp`; the port is taken from argv (`vis run -- 8080`, then `curl -i http://127.0.0.1:8080/health`).
  - `etl`: reads stdin and computes sum/average.
- `vis init [--lib|--bin]` creates `vis.toml` and `.gitignore` in the current directory without overwriting source files.
- `vis lsp --stdio` runs the JSON-RPC 2.0 language server over stdio (`Content-Length` frames, `initialize`/`shutdown`/`exit` lifecycle, document/workspace methods, `textDocument/documentLink` for local modules and `publishDiagnostics`); completion/quick-fix auto-import `use std/<module>` via `additionalTextEdits` (no duplicates, shared `goi_y` helper — `ST-1374`); see the full specification in [JSON-RPC/LSP protocol](../vi/lsp-jsonrpc.md) (Vietnamese canonical).

## 14. Error-code explanation (`vis explain`)

```sh
vis explain VS0412
vis explain --long VS0301         # add Cause + Fix (codes with long descriptions)
vis explain --search divide       # search codes by keyword (all five languages)
vis explain VS0412 --lang en
vis explain VS0412 --lang all     # vi + en + ja + zh + ko
vis explain --list --json
```

- All 59 codes have Vietnamese, English, Japanese, Chinese, and Korean catalog text. `--lang vi|en|ja|zh|ko` applies to `explain` and to diagnostics emitted by `check` / `run`. The `--lang all` form is available only for `vis explain`.
- `VIS_LANG=vi|en|ja|zh|ko` sets the default language for `vis explain`, for diagnostic messages in `check` / `run`, and for `cause`/`fix` fields in `vis check --json --with-help`. `--lang` overrides the environment variable; invalid values are ignored. If neither is provided, `[diagnostics] lang` from the nearest `vis.toml` is used.
- `--lang all` prints five lines for a single code; with `--list` it prints five sections (`# vi` / `# en` / `# ja` / `# zh` / `# ko`). `--json` does not support `all` (to preserve the single-record machine-readable contract).
- `--long` (for a single code, not with `--list`) adds **Cause** and **Fix** in the selected language; `--json` adds `cause` and `fix`. All 59 codes in the catalog currently have long descriptions (counted dynamically by `vis explain --list`); a code outside the catalog is treated as incorrect usage (exit code `2`). This is a code catalog, not a substitute for program diagnostics.
- `--search <keyword>` filters the 59 codes by code, short description, or `--long` cause/fix text across all five languages (case-insensitive; whitespace-separated words are ANDed). No match produces no output and exits with code `0` (or `{"codes":[]}` for `--json`). `--lang all` prints five sections. `--search` cannot be combined with a code argument, `--list`, or `--long` (exit code `2`).
- Program diagnostics (`vis check` / `vis run` / `vis repl` / `vis bundle` / `vis doc`) use `--lang` / `VIS_LANG` / `[diagnostics] lang` for the 45 structural `MsgId` templates and the 631-entry Tier-1 catalog (ST-1242); `vis fmt` (ST-1294) carries `msg_id`/`args` on `FmtError` so parser diagnostics are localized with full catalog detail in all five languages, while lexer diagnostics without a catalog template use the short catalog sentence in the selected language; suggestion titles (`suggestion.title` / `--fix --dry-run`) also follow `--lang` (ST-1254). Variants without a localized template or arguments fall back to the short catalog sentence in non-Vietnamese languages, while `vi` preserves the original message. See [Multilingual diagnostics](../vi/chan-doan-da-ngu.md) for scope details.

## 15. Exit codes

| Code | Meaning |
|---:|---|
| `0` | Success. |
| `1` | Diagnostics reported (`check` / compiler), `main` returned `Result.Err`, a test failed, or `fmt --check` detected required changes. |
| `2` | Incorrect CLI usage, syntax/type/permission errors, or a denied capability (including `VS0604`). |
| `3` | Kernel sandbox enforcement could not be applied. |
| `4` | `--sandbox-check` could not read LSM state. |
| `101` | Runtime trap (`VS05xx`). |
| `130` | Ctrl-C in the REPL. |

## 16. Minimal CI pattern

```sh
set -eu
vis fmt --check src/
vis check --json app.vis > check.json || { cat check.json; exit 1; }
vis test --json --fail-fast --jobs 4
```

The example above uses `sh` (Linux/macOS/Git Bash). On PowerShell, set `$ErrorActionPreference = "Stop"` and run the equivalent `vis` commands.

For GitHub Actions, install ViScript with `install.sh` / `install.ps1` (see [Getting started](guide/getting-started.md)) and then run the same three commands; no `cargo` toolchain is required on the CI runner.

## 17. See also

- Full CLI specification: [SPEC.md](../SPEC.md), §9 (single-file bundle: §9.2b).
- Multi-file bundling as a project workflow: [Project handling](../vi/xu-ly-du-an.md), §8.
- Installation and `visup`: [VISUP.md](../VISUP.md).
- Exit-code / ABI compatibility contract: [COMPATIBILITY.md](../COMPATIBILITY.md).
- Multilingual diagnostics scope: [Multilingual diagnostics](../vi/chan-doan-da-ngu.md).
