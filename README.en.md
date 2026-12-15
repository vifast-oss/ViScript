<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
<p align="center">
  <img src="resources/brand/viscript-icon.svg" alt="ViScript" width="104" height="104">
</p>

<p align="center">
  🇻🇳 <a href="README.md">Tiếng Việt</a> · 🇬🇧 <strong>English</strong> · 🇯🇵 <a href="README.ja.md">日本語</a> · 🇨🇳 <a href="README.zh.md">简体中文</a> · 🇰🇷 <a href="README.ko.md">한국어</a>
</p>

# ViScript

**A modern, safe programming language that is easy to use right away - Python-like concise syntax, Rust-like static type checking, with support for naming and error diagnostics in Vietnamese.**

Version: **`v0.7.0`** · current public release <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.7.0" target="_blank" rel="noopener noreferrer"><code>v0.7.0</code></a> · No pointers, no `unsafe`, no class inheritance · Run with a single `vis run` command.

Try it right now on the web (playground, REPL, mini-game and a 23-lesson tour): <a href="https://viscript.vifast.org/" target="_blank" rel="noopener noreferrer">https://viscript.vifast.org/</a> · Download the latest release at <a href="https://github.com/vifast-oss/ViScript/releases/latest" target="_blank" rel="noopener noreferrer">GitHub Releases</a>.

---

## 1. Installation

The fastest way is to install the version manager **`visup`** - it automatically downloads the official release, performs mandatory SHA-256 verification and installs the `vis` command (no need to install Rust or compile it yourself).

### Linux and macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

The installer automatically installs `visup`, downloads the latest toolchain from the stable channel and sets it as the default.
Open a new terminal to pick up the new `PATH` (the installer selects the profile file from `$SHELL`:
`~/.zshrc` for zsh, `~/.bashrc`/`~/.profile` for bash, and prints the load command), or add
`export PATH="$HOME/.vis/bin:$PATH"` for the current terminal. Run the exact same one-liner above at any
time to update both `visup` and the toolchain (`visup self update` + `visup update stable`).

### Windows (PowerShell)

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

*(Reopen PowerShell after running `install.ps1` to pick up the new `PATH`, or add `$env:USERPROFILE\.vis\bin` to `PATH`. Run the two lines above again to update.)*

> **New to ViScript?** Read [Quick start](docs/en/getting-started.md) - 5 minutes from installation
> to your first program, with an exit-code table and the real limitations you need to know.

### Checking after installation

```sh
vis --version     # vis 0.7.0
visup --version   # visup 0.7.0 (+net-sig)
```

### VS Code extension (optional)

Download the `viscript-0.7.0.vsix` file from <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.7.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.7.0</code></a> and install it to get syntax highlighting, autocompletion (including after `.`), go to definition and instant error reporting via `vis lsp`:

```sh
code --install-extension viscript-0.7.0.vsix
```

> **Offline installation or downloading the binary directly:** see the release assets at <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.7.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.7.0</code></a>, the guide [`docs/VISUP.md`](docs/VISUP.md), or [Building from source](#building-from-source). The macOS binary is not yet officially signed by Apple; if Gatekeeper blocks it when downloaded through a browser, remove the quarantine with `xattr -d com.apple.quarantine <path-to-vis>`.

---

## 2. Get started in 60 seconds

### Option 1 - Run a `.vis` file right away

Create the file `hello.vis`:

```python title="ViScript"
let name = "ViScript"
print("Hello, {name}!")
```

Run:

```sh
vis run hello.vis
```

```text
Hello, ViScript!
```

### Option 2 - Try it directly in the REPL

```sh
vis repl
```

Type an expression to run it immediately; use `:type <expression>` to see its type, `:help` to see the commands, `:quit` to exit.

**Try it in the browser, no installation needed**: build the playground package with
`bin/vis-web-build --apply` and then open `web/dist/` in a browser (the playground runs
WASM right inside the tab, with built-in lessons in [`web/server/static/examples.json`](web/server/static/examples.json)).

### Option 3 - Create a complete project

```sh
vis new my-app
cd my-app
vis run               # run the program (entry `src/main.vis` in vis.toml)
vis check             # syntax + type check without running
vis test              # run the test suite (tests/smoke.vis)
vis bench             # run bench fn micro-benchmarks
vis fmt --write .     # normalize source formatting
```

---

## 3. Everyday usage guide

### Passing command-line arguments

Pass arguments to the program after `--` and receive them via `main(args: list[str])`:

```python title="ViScript"
fn main(args: list[str]):
    let name = args.get(0) ?? "friend"
    print("Hello, {name}!")
```

```sh
vis run hello.vis -- Alex
vis hello.vis -- Alex            # auto-route: same as `vis run hello.vis -- Alex`
```

### Running a snippet of code quickly

`vis run -e '<code>'` runs inline source code, with no need to create a file and no bytecode caching:

```sh
vis run -e 'print("Hello, ViScript!")'
vis run --interp -e 'print(1 + 2)'   # HIR interpreter engine (reference/debug)
```

The first `#!...` line in a script file is ignored like a `#` comment, so you can use a shebang:

```python title="ViScript"
#!/usr/bin/env vis
fn main():
    print("runs directly")
```

```sh
chmod +x hello.vis
./hello.vis
```

### Bytecode VM (default) and `--interp`

By default `vis run`/`vis test`/`vis bench` run on the **bytecode VM** (4–19× faster than the interpreter engine, automatically caching bytecode for the next run). Add `--interp` to run with the HIR interpreter (the reference/debug engine). The legacy `--vm` flag has been removed (rejected as an unknown flag, exit 2).

```sh
vis run hello.vis
vis run --interp hello.vis   # reference engine (slower)
```

### Safe file read/write with `cap[...]` permissions

From `v0.1.0`, ViScript **enables permission protection by default (`--strict-caps`)**: a program cannot arbitrarily read/write files or call the network if it has not declared the `cap[...]` permission on `main`:

```python title="ViScript"
use std/fs

fn main(data: cap[Dir] @ p"./data") -> Result[(), Error]:
    let content = fs.read("./data/notes.txt")?
    print(content)
    Ok(())
```

Run it when `./data/notes.txt` already exists, or widen the permission root `data` with `--grant`
(here `.`, so the path `./data/...` in the code still lies inside the cap):

```sh
vis run read.vis --grant data=.
```

- To check what permissions a program requires before running it: `vis run --dry read.vis`.
- To temporarily disable the permission-checking mechanism when writing quick test scripts: add `--no-strict-caps` (or `--audit-caps` to only print warnings).
- On Linux, add `--sandbox` to enable the filesystem isolation layer using the Linux kernel's Landlock.

### Understanding and fixing errors instantly

Every compile-time or runtime error has a clear `VSxxxx` code:

```text
prog.vis:3:7: error VS0414: operator `+`: `str` and `int` have mismatched types/units
```

Look up a detailed explanation (supports Vietnamese, English, 日本語, 简体中文, 한국어):

```sh
vis explain VS0412
vis explain --lang en VS0412
vis explain --list
```

### Package management (`vis add`, `vis pkg`) & version management (`visup`)

```sh
vis add <name>[@<req>]          # add a package to vis.toml + vis.lock and fetch into the store
vis add github:user/repo@v0.2.0 # package straight from GitHub (no registry needed)
vis remove <name>               # remove a package and update vis.lock
vis sync                        # sync vis.toml + vis.lock into $VIS_HOME/store
vis update                      # update within existing constraints
vis pkg vendor                  # copy packages into ./vendor for offline/air-gapped use
vis pkg verify                  # verify manifest/tree integrity (and signature when present)
vis pkg pack | publish | keygen # pack, publish to a Sparse Index, generate keys

visup install stable            # install toolchain from the visup-channel2 channel
visup check                     # check for a newer channel release
visup update                    # update (idempotent when already current)
visup self update               # update visup itself
visup doctor                    # diagnose VIS_HOME/toolchain/shim
visup show                      # show the vis version in use
```

`visup` keeps everything under a single `$VIS_HOME` (default `~/.vis`); pin a project toolchain with
`[toolchain] vis = "..."` in `vis.toml`. Details: [`docs/VISUP.md`](docs/VISUP.md).

### Summary of commonly used commands

| Command | Purpose |
|---|---|
| `vis run [flags] <file.vis> [-- args…]` | Run a program (default **VM**; `-e <code>`, `--interp`, `--stdin`, `--time`, `--grant`, `--dry`, `--sandbox`, `--workers N`) |
| `vis <file.vis\|.vish\|.visb> [-- args…]` | Auto-routes like `vis run` |
| `vis check [--stdin] [--json] <files…>` | Check syntax and types without running |
| `vis test [--interp] [--filter <name>] [path]` | Run `test fn` functions and the fixture suite (default **VM**) |
| `vis bench [--interp] [--filter <name>] [--list] [--json] [path]` | Measure `bench fn` micro-benchmarks (default **VM**, in-process timing) |
| `vis add <spec> … \| vis remove <name> \| vis sync \| vis update` | Add/remove/sync/update packages (`vis.toml` + `vis.lock` v4) |
| `vis fmt [--write\|--check [--diff\|--stat\|--json\|--list]] <file\|directory>` | Format source code (supports `--normalize-space`, `--normalize-use`) |
| `vis new <directory> [--template bin\|lib\|http\|cli\|etl]` | Quickly create a sample project structure (`vis.toml`, `.gitignore`, `src/`, `tests/smoke.vis`) |
| `vis init [--lib\|--bin]` | Initialize `vis.toml` + `.gitignore` in the current directory (does not overwrite sources) |
| `vis watch [--once] <check\|run\|test> <file> [-- args…]` | Automatically re-run when a file changes (polling, debounce) |
| `vis bundle <file.vis> [-o out.visb] [--force]` | Bundle the entire module graph into a single `.visb` file |
| `vis repl` | Open a line-by-line interactive runtime environment |
| `vis explain [--lang vi\|en\|ja\|zh\|ko\|all] <VSxxxx>` | Explain an error code in detail (5 languages) |
| `vis doc <path\|--std> [--format md\|json\|html] [--out <dir>] [--module <name>] [--public-only]` | Generate Markdown/JSON/HTML docs from `##` comments or look up `std.*` |
| `vis pkg <command>` | Publish & manage registries (`pack`, `publish`, `vendor`, `list`, `tree`, `outdated`, `verify`, `keygen`, `gc`) |
| `vis cache [--path\|--clear]` | View or clear the bytecode cache |
| `vis version [--json]` | Print the `vis`/toolchain version (JSON for CI) |
| `vis plugin check\|run <plugin.wasm>` | Check/run a WASI plugin |
| `vis lsp --stdio` | Start the Language Server for editors |
| `vis doctor [--json]` | Check environment information & build features |

---

## 4. Learn the syntax in 5 minutes

Every snippet below is a complete ViScript program (automatically checked by `test/readme-examples.py`) - copy it into a `.vis` file and run `vis run`.

### Variables (`let`, `var`), functions and conditionals

```python title="ViScript"
let name = "Alex"     # let: immutable (cannot reassign)
var age = 17          # var: mutable
age += 1

fn grade(score: float) -> str:
    if score >= 8.0:
        "Excellent"
    elif score >= 6.5:
        "Good"
    else:
        "Keep trying"

print("Hello {name} ({age} years old) - {grade(8.5)}")
```

```text
Hello Alex (18 years old) - Excellent
```

> The last line in a function body automatically is the return value (no `return` needed). Indent with 4 spaces.

### Loops, lists, `set`, `map` and `stream`

```python title="ViScript"
for i in 0..3:
    print("round {i}")

let xs = [1, 2, 3, 4]
print(xs.map(x => x * 2))
print(xs.filter(x => x > 2).sum())

let seen = set{1, 2, 2, 3}
print(seen.len(), seen.has(2))

let scores = {"Alice": 8.5, "Bob": 7.0}
print(scores["Alice"], scores.keys())

# stream[T]: lazy pull processing (no intermediate list)
let result = xs.stream().filter(x => x % 2 == 0).map(x => x * 10).collect()
print(result)
```

```text
round 0
round 1
round 2
[2, 4, 6, 8]
7
3 true
8.5 [Alice, Bob]
[20, 40]
```

> `0..3` is `0, 1, 2`; to include `3` as well, write `0..=3`.

### Records (`type`), `enum`, `match` and `trait` / `dyn Trait`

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

let s1 = Student(name: "Alice", score: 8.5)
let s2 = s1 with score: 9.0
let group: list[dyn Describe] = [s1, s2]
for x in group:
    print(x.describe())
print(area(Shape.Circle(2.0)))
```

```text
Alice: 8.5
Alice: 9
12.56
```

> There is no `class` or inheritance. `with` creates a new record without modifying the old one; `match` must cover every branch.

### Optional values (`T?`) and error handling (`Result`)

```python title="ViScript"
fn divide(a: int, b: int) -> Result[int, str]:
    if b == 0:
        return Err("division by zero")
    Ok(a // b)

fn main():
    let xs = [10, 20, 30]
    let o = xs.get(1)            # Some(20)
    if let Some(v) = o:
        print("has {v}")
    print(xs[9]? ?? -1)          # safe index returns T?, default -1

    print(divide(10, 2))
    print(divide(10, 0))

    let r = divide(10, 0)
    let result = r else err:
        print("error: {err}")
        return
    print(result)
```

```text
has 20
-1
Ok(5)
Err(division by zero)
error: division by zero
```

> `/` always returns `float` (`7 / 2 == 3.5`); `//` is integer division (`7 // 2 == 3`). Use `int(x)` / `float(x)` to coerce numeric types, or `str.parse_int` / `str.parse_float` for strings.

### Built-in measurement units & JSON

```python title="ViScript"
use std/json

type Loan:
    name: str
    amount: int

print(1kb + 1kib)     # size: mixing units (e.g. 1kb + 1h) is a compile error
print(2h + 30m)       # duration

let k = Loan(name: "Book", amount: 80000)
let text = json.encode(k) else err:
    print("encoding error: {err}")
    return
print(text)
print(json.decode(text))
```

```text
2.02kb
2h30m
{"name":"Book","amount":80000}
Ok(Obj({"name": Str(Book), "amount": Num(80000)}))
```

### Concurrency with `async`, `spawn` and `chan` channels

```python title="ViScript"
async fn put(ch: Chan[int], v: int) -> ():
    let _ = ch.send(v)

fn main():
    let ch = chan[int](0)       # rendezvous channel (unbuffered)
    let w = spawn put(ch, 42)
    let got = ch.recv() ?? 0
    let _ = await w
    print(got)
```

```text
42
```

### Writing tests right in the file

```python title="ViScript"
fn add(a: int, b: int) -> int:
    a + b

test fn add_positive():
    assert add(1, 2) == 3

test fn add_negative():
    assert add(-1, -2) == -3
```

Run `vis test add.vis`:

```text
TAP version 13
1..2
ok 1 - add_positive
ok 2 - add_negative
```

### Quick notes for newcomers

| Commonly confused | The correct way in ViScript |
|---|---|
| Reassigning a `let` variable | `let` is immutable; to change the value, use `var` |
| `1 < x < 10` | Write it explicitly: `1 < x and x < 10` |
| `7 / 2` yields an integer | `/` always yields `float` (`3.5`); use `//` for integer division (`3`) |
| `xs[9]` out of range | Use `xs[9]?` or `xs.get(9)`, which return `T?` instead of trapping |
| A `match` missing a branch | You must list every branch, or add `_` |
| File access reports `VS0604` | `--strict-caps` is on by default - declare `cap[Dir]` on `main`, or use `--no-strict-caps` for quick trials |

### Quick reference: ViScript ↔ Python ↔ Rust

| Task | ViScript | Python | Rust |
|---|---|---|---|
| Immutable / mutable variable | `let x = 1` / `var x = 1` | `x = 1` | `let x = 1;` / `let mut x = 1;` |
| Function | `fn f(x: int) -> int:` | `def f(x):` | `fn f(x: i64) -> i64 { }` |
| Conditional | `if` / `elif` / `else:` | identical | `if` / `else if` / `else` |
| Loop | `for i in 0..3:` | `for i in range(3):` | `for i in 0..3 { }` |
| Collections | `[1, 2]` / `set{1, 2}` / `{"a": 1}` | `[1, 2]` / `{1, 2}` / `{"a": 1}` | `vec![]` / `HashSet` / `HashMap` |
| Data types | `type U:` / `enum S:` | `@dataclass` / `Enum` | `struct U` / `enum S` |
| Missing value & error | `int?`, `None`, `??` / `Result[T, E]`, `?` | `int \| None` / `try/except` | `Option<i64>` / `Result<T, E>` |
| String formatting | `"Hello {name}, {x:.2}"` | `f"Hello {name}, {x:.2f}"` | `format!("Hello {name}, {x:.2}")` |

---

## 5. Supported platforms & Standard library

| Platform | Support level (`v0.7.0`) |
|---|---|
| **Linux `x86_64`** | **Tier 1** - `.tar.gz` package, `visup`, Landlock `--sandbox` available |
| **Windows `x86_64`** | **Tier 1** - `.zip` package, `visup.exe` available (path-based permission checking `FsGuard`, no Landlock); CSPRNG `crypto.*` uses `ring::rand::SystemRandom` (`windows-csprng` feature, since `v0.7.0`; older releases trap `VS0604`) |
| **macOS `arm64` and `x86_64`** | **Tier 1** - `.tar.gz` package, `visup` available (no Landlock; the x86_64 build has been smoke-tested via Rosetta) |
| **WASI (`wasm32-wasip1`)** | Runner with preopen scope (`vis-host-wasm`) |

**Standard library (`API-STD = 462` on `main` after `v0.7.0` (the `v0.7.0` release froze 457; +4 functions `ST-975/VD-922`: `bytes.get`, `list.get_or`, `base64.encode_bytes`/`decode_bytes`), 29 modules, after `ST-878/VD-904` (`time.monotonic_ns`, `assert_eq`/`assert_ne`/`assert_err`, `bench fn`/`vis bench`) and `ST-873/VD-897` (`fs.read_raw`/`write_raw`, `proc.run_out`/`run_with_out` + `ProcOut`, Windows CSPRNG; earlier `ST-842/VD-875` added `http.resp_bytes`, `ST-793/VD-827` added `list.min_max`/`map.values_sorted`), 29 modules; the `v0.4.0` release froze it at 318):** `std.fs` (including read_json/write_json/write_lines, remove_dir/remove_all, `modified`, `copy_all`, `replace`, `read_raw`/`write_raw` with the real `bytes` type), `std.path`, `std.str` (including `parse_int_or`/`parse_float_or`/`parse_bool_or`, `remove_prefix`/`remove_suffix`, `slice` by Unicode scalar, Unicode `is_alphabetic`, `escape_html`), `std.list` (including `insert`/`dedup`/`sum_by`/`take_last`/`drop_last`/`repeat`/`split_at`; frequency/group_by/partition + sort_desc/sort_by_desc + reduce + `slice` + `first`/`last`/`stdev`/`count`/`take_while`, `std.map` (including insert/invert/filter/get/from_entries), `std.json` (including `decode_lines`/`encode_lines` NDJSON), `std.time` (UTC ISO-8601 + customizable `format`, sync-only `sleep_ms`, `parse_duration`/`format_duration`, `parse_with`, `weekday`/`add_days`/`parts`), `std.crypto` (SHA-256/SHA-512, HMAC-SHA256/512, `ct_eq`, hex, `random_bytes`/`random_token`/`uuid_v4`; CSPRNG uses `/dev/urandom` on Unix, `ring` on Windows via the `windows-csprng` feature, WASI traps `VS0604`), `std.hash` (CRC-32 IEEE), `std.net`, `std.http` (HTTP/1.1 keep-alive & HTTP/2, TLS, `gzip`, `request`/`post`/`put`/`patch`/`delete`, `HttpResp`, `serve`/`serve_once`/`resp`/`resp_bytes`/`json`, `get_json`/`get_json_timeout`), `std.sqlite` (including `as_int`/`as_str`/`as_float`, `row_maps`, `row_map`, `as_bool`, `transaction`), `std.math` (pure f64/i64; gcd/lcm/is_prime; signum/is_finite; atan/cbrt/tanh; `min_int`/`max_int`/`clamp_int`/`signum_int`), `std.base64` (standard + URL-safe), `std.env` (get/has/vars/os/arch/home_dir/temp_dir/get_or/require/parse), `std.io` (eprint/eprintln/is_tty/read_stdin), `std.rand` (seeded/int/float/bool/bytes/uuid/choice/shuffle; deterministic PRNG, not CSPRNG), `std.url` (encode/decode/parse/parse_query/build_query/join), `std.csv` (parse/encode RFC 4180, `column_index`/`column`/`records`/`encode_records` + `parse_with`/`encode_with` with a custom delimiter), `std.regex` (is_valid/is_match/find/find_all/group/replace_first/replace_all/split/captures/captures_all/escape via `regex-lite`), `std.proc` (run/run_with for external programs, argv-only, mapping stdout/stderr/code/ok; `run_with` additionally sets cwd + env; `run_out`/`run_with_out` return the `ProcOut{code:int, stdout:str, stderr:str}` record; `pid`/`exit`), `std.bytes` (len/slice/concat/from_str/from_list/from_hex/to_str/hex/list/starts_with/ends_with/index_of on the real `bytes` type; Python-style `slice`, strict UTF-8 `to_str`), `std.json` helper (`get_path/as_str/as_int/as_float/as_bool/as_list/as_map/is_null/pointer/merge_patch` + `get_path_str/int/bool/float/list/map` + `set_path`/`remove_path`/`set_pointer`/`remove_pointer` and typed `pointer_str/int/bool/float`), `std.toml` (decode/encode subset: tables, dotted keys, arrays of tables, string/number/array/inline table; date/time not yet supported), `std.args` (parse/help: spec `long|short:kind=default`, returns a `Json` tree; supports `--`, `--k=v`, `-sV`, combining short flags), `std.log` (debug/info/warn/error/with_fields; filtered by `VIS_LOG_LEVEL`, `VIS_LOG_FORMAT=text|json`, writes to stderr, no timestamp), `std.ini` (parse/encode flat INI `section.key`, `;`/`#` comments, quotes + escapes), `std.semver` (is_valid/compare for SemVer 2.0.0; `compare` ignores build metadata), `std.bit` (7 bit ops `band`/`bor`/`bxor`/`bnot`/`shl`/`shr`/`ushr`), `std.term` (`supports_color`/`paint`/`table`/`width`). Full signatures (including `fs.read_lines_stream`/`temp_dir`/`temp_file`, `proc.spawn`, `csv.stream`, `json.decode_lines_stream`, 12 `bytes` endian helpers, `sqlite.transaction`/`as_bool`/`row_map`, `time.monotonic_ns`): `vis doc --std` or [`docs/thu-vien-chuan.md`](docs/thu-vien-chuan.md).

---

## 6. Keep learning & Documentation

- [`CHEAT-SHEET-ViScript.md`](CHEAT-SHEET-ViScript.md) - detailed lookup table ViScript ↔ Python ↔ Rust ↔ TS/JS.
- [`web/server/static/content/examples/`](web/server/static/content/examples/) - runnable examples: `xin-chao.vis`, `var-vong-lap.vis` (var/range), `ham.vis`, `danh-sach.vis`, `danh-sach-nang-cao.vis` (min_by/max_by/count/remove_at), `don-vi.vis`, `test.vis`, `bao-cao-lop.vis`, `cli-chao.vis`, `csv-join.vis`, `args-log.vis` (args+log+env), `toml-config.vis` (TOML+merge_patch), `tsv-report.vis` (CSV with TSV delimiter), `etl-sqlite.vis` (CSV→SQLite), `log-analyzer.vis` (regex captures), `version-gate.vis` (SemVer gate), `bao-cao-so.vis` (group_by + math), `json-cau-hinh.vis` (fs/JSON), `chuoi-unicode.vis` (Unicode scalar), `tong-hop.vis` (reduce + sort_desc + map.invert), `ten-tieng-viet.vis` (Vietnamese names with diacritics), `ban-ghi-with.vis` (type + with), `enum-match.vis` (enum/match), `ket-qua-result.vis` (Result + ?), `closure-ham-bac-cao.vis` (closure/set), `bat-dong-bo-async.vis` (async/await + spawn), `trait-impl.vis` (trait/impl), `dyn-trait.vis` (dyn Trait), `kenh-chan.vis` (chan), `duong-dan.vis` (path), `chuoi-bao-cao.vis` (str), `json-sua.vis` (JSON patch), `csv-tong-hop.vis` (CSV), `url-truy-van.vis` (URL), `thoi-gian.vis` (time), `bytes-bam.vis` (bytes/SHA-256/base64), `thong-ke.vis` (list/map), `mang-echo.vis` (net loopback), `tep-walk.vis` (fs walk/glob), `don-thu-muc.vis` (fs remove_dir/remove_all), `http-get.vis` (http client + mock), `sqlite-giao-dich.vis` (transaction + NULL). Table of contents by task: [`web/server/static/content/examples/README.md`](web/server/static/content/examples/README.md).
- [`docs/VISUP.md`](docs/VISUP.md) - full guide to installation, switching versions, signature verification and offline use with `visup`.
- [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) - comparison measurement results for ViScript (interp/VM) against Python 3 and Rust on 12 micro-benchmarks, including how to reproduce them.
- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) - public stable contract for `v0.7.0` (released 2026-12-15; SemVer `0.x`).
- [`docs/SPEC.md`](docs/SPEC.md) & [`docs/SPEC-lex.md`](docs/SPEC-lex.md) - full normative specification of the lexical rules, syntax, type system, permissions and CLI.
- [`editors/vscode/README.md`](editors/vscode/README.md) - installation and configuration of the VS Code extension.

---

## Building from source

If you want to build directly from the source repository (requires **Rust `1.100.1`** - pinned by the repo via [`rust-toolchain.toml`](rust-toolchain.toml), install it at <a href="https://rustup.rs" target="_blank" rel="noopener noreferrer">rustup.rs</a>):

```sh
git clone https://github.com/vifast-oss/ViScript.git
cd ViScript
./vis run web/server/static/content/examples/xin-chao.vis
```

On Windows, run the `sh` commands in this section in **Git Bash** or **WSL** (PowerShell does not
understand `./` sh scripts directly).

Package the release binary (without internal test binaries):

```sh
./bin/vis-release
```

### Repository structure & Contributing

- `crates/` - 24 Rust crates in the main workspace (`0.7.0` released 2026-12-15), 5-layer DAG architecture, 0 `unsafe`.
- `vis-host-wasm/` - independent workspace for the WASI runner (`wasm32-wasip1`).
- `bin/` - development and release toolset (`vis`, `vis-dev`, `vis-release`, `vis-targets`, …).
- `docs/`, `web/server/static/content/examples/`, `test/`, `editors/vscode/` - specifications, examples, test suite and the VS Code extension.

Before submitting a PR, run the mandatory gate `./vis-dev gate --fast` and read [`CONTRIBUTING.md`](CONTRIBUTING.md) together with [`AGENTS.md`](AGENTS.md). The ViScript code blocks in the README use the fence `python title="ViScript"` so that GitHub can temporarily syntax-highlight them (see [`infra/linguist/`](infra/linguist/)) and are automatically checked by `python3 test/readme-examples.py`.

## License

Source code is released under the dual license **MIT OR Apache-2.0**.

The logo, wordmark and brand assets in [`resources/brand/`](resources/brand/) are **not** covered by those two licenses - see [`TRADEMARKS.md`](TRADEMARKS.md).
