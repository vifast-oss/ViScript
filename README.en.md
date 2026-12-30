<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
<p align="center">
  <img src="resources/brand/viscript-icon.svg" alt="ViScript" width="104" height="104">
</p>

<p align="center">
  🇻🇳 <a href="README.md">Tiếng Việt</a> · 🇬🇧 <strong>English</strong> · 🇯🇵 <a href="README.ja.md">日本語</a> · 🇨🇳 <a href="README.zh.md">简体中文</a> · 🇰🇷 <a href="README.ko.md">한국어</a>
</p>

# ViScript

**ViScript is a statically typed programming language with Python-like syntax and Rust-inspired safety constraints. It supports Vietnamese identifiers and localized diagnostic messages.**

Version: **`v0.91.0`** (public release, 2026-12-30) · previous <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.90.0" target="_blank" rel="noopener noreferrer"><code>v0.90.0</code></a> · No pointers, no `unsafe`, no class inheritance · Single-command execution via `vis run`.

Try it right now on the web (playground, REPL, mini-game and a 23-lesson tour): <a href="https://viscript.vifast.org/" target="_blank" rel="noopener noreferrer">https://viscript.vifast.org/</a> · Download the latest release at <a href="https://github.com/vifast-oss/ViScript/releases/latest" target="_blank" rel="noopener noreferrer">GitHub Releases</a>.

---

## 1. Installation

The recommended installation method is the **`visup`** toolchain manager, which downloads the official release, performs mandatory SHA-256 verification, and installs the `vis` command. A Rust toolchain is not required for binary installation.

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

> **New to ViScript?** Read [Quick start](docs/en/guide/getting-started.md) - 5 minutes from installation
> to your first program, with an exit-code table and the real limitations you need to know.

### Checking after installation

```sh
vis --version     # vis 0.91.0
visup --version   # visup 0.91.0 (+net-sig) (+embedded-key 6b8cd006…)
```

### VS Code extension (optional)

Download the `viscript-0.91.0.vsix` file from <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.91.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.91.0</code></a> and install it to get syntax highlighting, autocompletion (including after `.`), go to definition and instant error reporting via `vis lsp`:

```sh
code --install-extension viscript-0.91.0.vsix
```

> **Offline installation or downloading the binary directly:** see the release assets at <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.91.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.91.0</code></a>, the guide [`docs/VISUP.md`](docs/VISUP.md), or [Building from source](#building-from-source). The macOS binary is not yet officially signed by Apple; if Gatekeeper blocks it when downloaded through a browser, remove the quarantine with `xattr -d com.apple.quarantine <path-to-vis>`.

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
- Since `v0.13.0`, `cap[Env]`/`cap[Term]` are enforced: `env.get/has/get_or/require` require `cap[Env] @ "NAME"` (or bare/`@ "*"`), `env.vars` filters by allowlist, and `std/term.*` plus `io.is_tty`/`read_line`/`read_stdin` require `cap[Term]`; missing one traps `VS0604` (naming only the variable).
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
visup update --allow-downgrade  # only when an intentional downgrade is required
visup self update               # update visup itself
visup self update --allow-downgrade # only when an intentional visup downgrade is required
visup doctor                    # diagnose VIS_HOME/toolchain/shim
visup show                      # show the vis version in use
```

`visup` keeps everything under a single `$VIS_HOME` (default `~/.vis`); pin a project toolchain with
`[toolchain] vis = "..."` in `vis.toml`. `visup update`/`self update` block downgrades by default; use `--allow-downgrade` only when intentional. The `visup-channel2` channel uses Ed25519-signed manifests (fail-closed on missing/invalid signatures). The `--require-sign` flag belongs to `bin/vis-release-assets` (not `visup`) and is used together with `--sign` for official release assets. Details: [`docs/VISUP.md`](docs/VISUP.md).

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

| Platform | Support level (`v0.45.0`) |
|---|---|
| **Linux `x86_64`** | **Tier 1** - `.tar.gz` package, `visup`, Landlock `--sandbox` available |
| **Windows `x86_64`** | **Tier 1** - `.zip` package, `visup.exe` available (path-based permission checking `FsGuard`, no Landlock); CSPRNG `crypto.*` uses `ring::rand::SystemRandom` (`windows-csprng` feature, since `v0.7.0`; older releases trap `VS0604`) |
| **macOS `arm64` and `x86_64`** | **Tier 1** - `.tar.gz` package, `visup` available (no Landlock; the x86_64 build has been smoke-tested via Rosetta) |
| **WASI (`wasm32-wasip1`)** | Runner with preopen scope (`vis-host-wasm`) |

**Standard library (`API-STD = 685`, 36 modules in `v0.91.0` (no API change); historical `v0.90.0`: 665/35; `v0.89.0`: `665/35`, `v0.88.0`: `665/35`, `v0.87.0`: `665/35`, `v0.86.0`: `665/35`, `v0.85.0`: `665/35`, `v0.84.0`: `665/35`, `v0.83.0`: `665/35`, `v0.82.0`: `665/35`, `v0.81.0`: `665/35`, `v0.80.0`: `665/35`, `v0.79.0`: `665/35`, `v0.78.0`: `665/35`, `v0.77.0`: `665/35`, `v0.76.0`: `665/35`, `v0.75.0`: `665/35`, `v0.74.0`: `665/35`, `v0.73.0`: `665/35`, `v0.72.0`: `665/35`, `v0.71.0`: `665/35`, `v0.70.0`: `665/35`, `v0.69.0`: `665/35`, `v0.68.0`: `665/35`, `v0.67.0`: `665/35`, `v0.66.0`: `665/35`, `v0.65.0`: `665/35`, `v0.64.0`: `665/35`, `v0.63.0`: `665/35`, `v0.62.0`: `665/35`, `v0.61.0`: `665/35`, `v0.60.0`: `665/35`, `v0.59.0`: `665/35`, `v0.58.0`: `665/35`, `v0.57.0`: `665/35`, `v0.56.0`: `665/35`, `v0.55.0`: `665/35`, `v0.54.0`: `665/35`, `v0.53.0`: `665/35`, `v0.52.0`: `665/35`, `v0.51.0`: `665/35`, `v0.50.0`: `665/35`, `v0.49.0`: `665/35`, `v0.48.0`: `665/35`, `v0.43.0`: `665/35`, `v0.42.0`: `663/35`, `v0.41.0`: `661/35`, `v0.40.0`: `657/35`, `v0.39.0`: `654/35`, `v0.38.0`: `648/35`, `v0.37.0`: `643/35`, `v0.36.0`: `642/35`, `v0.35.0`: `641/35`, `v0.34.0`: `640/35`, `v0.33.0`: `639/35`, `v0.32.0`: `637/35`, `v0.31.0`: `635/35`, `v0.30.0`: `632/35`, `v0.29.0`: `630/35`, `v0.28.0`: `627/35`, `v0.27.0`: `624/35`, `v0.26.0`: `621/35`, `v0.25.0`: `618/35`, `v0.24.0`: `615/35`, `v0.23.0`: `612/35`, `v0.22.0`: `610/35`, `v0.21.0`: `608/35`, `v0.20.0`: `605/35`, `v0.19.0`: `603/35`, `v0.18.0`: `601/35`, `v0.17.0`: `599/35`, `v0.16.0`: `597/35`, `v0.15.0`: `594/35`, `v0.14.0`: `565/34`, `v0.13.0`: `502/34`, `v0.12.0`: `461/29`)** — `vis doc --std` or [`docs/en/stdlib-overview.md`](docs/en/stdlib-overview.md).

| Module | Highlights |
|---|---|
| `std/fs` | file read/write, `read_json`/`write_json`/`write_lines`, `remove_dir`/`remove_all`, `copy_all`/`replace`, `read_raw`/`write_raw` (`bytes`), `read_lines_stream`, `temp_dir`/`temp_file` |
| `std/path` | join/normalize/parts, `is_absolute`/`extension`/`file_name` |
| `std/str` | search/slice/replace, `parse_*_or`, `remove_prefix`/`remove_suffix`, Unicode-scalar `slice`, Unicode `is_alphabetic`, `escape_html` |
| `std/list` | `map/filter/reduce/sort/group_by/partition`, `insert`/`dedup`/`sum_by`/`take_last`/`drop_last`/`repeat`/`split_at`/`slice`, `min_max`/`first`/`last`/`stdev`/`count`/`get_or` |
| `std/map` | `get`/`insert`/`remove`/`keys`/`values`/`entries`, `invert`/`filter`/`from_entries`/`values_sorted` |
| `std/json` | `decode`/`encode`, `get_path`/`set_path`/`remove_path`/pointer, `merge_patch`, `decode_lines`/`encode_lines` (NDJSON) |
| `std/time` | 85 functions: UTC ISO-8601, `format`/`parse_with`, sync `sleep_ms`, `parse_duration`/`format_duration`, `weekday`/`add_days`/`parts`, `monotonic_ns`; since `v0.13.0`: RFC 3339 and IANA/DST `zone_offset`/`format_rfc3339_zone` (TZif v1–v4, `VIS_TZDIR`/`TZDIR`); since `v0.14.0`: 7 first-class types `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime` + 63 functions, DST gap/fold `reject\|earlier\|later\|compatible`, embedded 33-zone tzdb fallback on native (not bundled in WASM), method sugar `d.format()`/`i.epoch_ms()`… |
| `std/crypto` | SHA-256/512, HMAC-SHA256/512, `ct_eq`, hex, `random_bytes`/`random_token`/`uuid_v4` (CSPRNG: Unix `/dev/urandom`, Windows `ring`; WASI traps `VS0604`); since `v0.13.0`: `blake3`/`blake3_bytes`, `blake3_keyed`/`blake3_keyed_bytes` (32-byte hex, pure Rust, 32-byte key; no derive/XOF/SIMD yet) |
| `std/hash` | CRC-32 IEEE |
| `std/net` | TCP connect/listen/read/write (cap-gated); since `v0.13.0`: UDP `udp_bind`/`udp_local_addr`/`udp_send_to`/`udp_recv_from`/`udp_close` and DNS `resolve` (handle `U<n>`, `cap[Net]`, max_bytes 1..=65507, timeout 0 = block, non-UTF-8 ⇒ `Err`) |
| `std/http` | HTTP/1.1 keep-alive + HTTP/2 client, TLS, `gzip`; `request/get_json/...`; server `serve`/`serve_once`/`resp`/`resp_bytes`/`sse`/`json`; `parse_multipart`, `get_bytes`/`get_bytes_timeout` (from `v0.16.0`), `request_bytes`/`request_bytes_timeout` (from `v0.17.0`), `get_resp_bytes`/`get_resp_bytes_timeout` (from `v0.19.0`) |
| `std/sqlite` | parameterized queries, `row_maps`/`row_map`/`as_*`, `transaction` |
| `std/math` | f64/i64, `gcd/lcm/is_prime`, `signum`/`clamp_int`/`min_int`/`max_int`, trig/hyperbolic |
| `std/base64` | standard + URL-safe; `encode_bytes`/`decode_bytes`; `encode_url_bytes`/`decode_url_bytes` (from `v0.19.0`); `encode_url_str`/`decode_url_str` (from `v0.25.0`) |
| `std/env` | `get`/`has`/`vars`/`os`/`arch`/`home_dir`/`temp_dir`/`get_or`/`require`/`parse` |
| `std/io` | `eprint`/`eprintln`/`is_tty`/`read_stdin` |
| `std/rand` | seeded PRNG (deterministic, not CSPRNG): `int`/`float`/`bool`/`bytes`/`uuid`/`choice`/`shuffle` |
| `std/url` | `encode`/`decode`/`parse`/`parse_query`/`build_query`/`join` |
| `std/csv` | RFC 4180 parse/encode, `column`/`records`/`encode_records`, custom delimiter, `stream` |
| `std/regex` | `is_match`/`find`/`replace_*`/`split`/`captures`/`captures_all`/`escape` (`regex-lite`) |
| `std/proc` | `run`/`run_with`/`run_out`/`run_with_out` (`ProcOut`), `spawn`/`spawn_with` (timeout/idle/stderr), `pid`/`exit` |
| `std/bytes` | real `bytes`: `len/slice/concat/from_*`/`to_str`/`hex`/`list`, endian `read/write_u16/32/64_le/be`, `get`, `split`/`replace` (from `v0.23.0`), `join`/`split_once`/`rsplit_once` (from `v0.24.0`), `rsplit`/`replace_first`/`replace_last` (from `v0.25.0`), `trim`/`trim_start`/`trim_end` (from `v0.26.0`), `last_index_of`/`contains`/`count` (from `v0.27.0`), `trim_matches`/`trim_start_matches`/`trim_end_matches` (from `v0.28.0`), `trim_ascii`/`trim_ascii_start`/`trim_ascii_end` (from `v0.29.0`), `splitn`/`replace_n` (from `v0.30.0`), `eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` (from `v0.31.0`), `starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` (from `v0.32.0`), `find_ignore_ascii_case`/`contains_ignore_ascii_case` (from `v0.33.0`), `count_ignore_ascii_case` (from `v0.34.0`), `rsplitn` (from `v0.35.0`), `split_inclusive` (from `v0.36.0`), `split_terminator` (from `v0.37.0`), `is_ascii`/`is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace` (from `v0.38.0`), `is_ascii_hexdigit`/`is_ascii_lowercase`/`is_ascii_uppercase`/`is_ascii_control`/`is_ascii_graphic`/`is_ascii_punctuation` (from `v0.39.0`), `is_empty`/`repeat`/`reverse` (from `v0.40.0`), `remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` (from `v0.41.0`), `chunks`/`windows` (from `v0.42.0`), `chunks_exact`/`rchunks` (from `v0.43.0`) |
| `std/toml` | decode/encode subset (tables, dotted keys, array-of-tables, inline tables); since `v0.13.0`: RFC 3339 offset date-time as a normalized string; since `v0.14.0`: local date/time/local date-time as canonical strings (`1979-05-27`, `07:32:00`, `1979-05-27T07:32:00.123`) |
| `std/args` | parse CLI spec `long|short:kind=default` → `Json`, supports `--`/`--k=v`/combined flags |
| `std/log` | `debug/info/warn/error/with_fields`, `VIS_LOG_LEVEL`, `VIS_LOG_FORMAT=text|json` |
| `std/ini` | parse/encode flat INI `section.key`, `;`/`#` comments |
| `std/semver` | `is_valid`/`compare` (SemVer 2.0.0, ignores build metadata) |
| `std/bit` | `band`/`bor`/`bxor`/`bnot`/`shl`/`shr`/`ushr` |
| `std/term` | `supports_color`/`paint`/`table`/`width` |
| `std/text` | since `v0.13.0`: `normalize` (NFC/NFD/NFKC/NFKD), approximate `casefold`, approximate UAX #29 `graphemes`, `word_count` |
| `std/compress` | since `v0.13.0`: gzip/zlib on `bytes` (`gzip_encode`/`gzip_decode`/`zlib_encode`/`zlib_decode`; `MultiGzDecoder`, 64 MiB cap); since `v0.20.0`: raw DEFLATE RFC 1951 (`deflate_encode`/`deflate_decode`, 64 MiB cap); since `v0.21.0`: `gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` (level 0..=9, out of range ⇒ `Err`) |
| `std/coll` | since `v0.13.0`: `sorted_insert`/`sorted_remove`/`merge_sorted` (`Result[list[T], Error]`, error on unsorted/`NaN`), `rotate_left`/`rotate_right` (`list[T]`) |
| `std/testing` | since `v0.13.0`: `assert_eq`/`assert_ne`/`assert_true`/`assert_false`/`assert_ok`/`assert_err` (`Result[(), Error]`, never panic) |
| `std/shell` | since `v0.13.0`: pure POSIX & Windows argv quote/join/split (`Result[..., Error]`, NUL ⇒ `Err`, no expansion, not `cmd.exe` escaping) |

> Release note: **`v0.91.0`** (2026-12-30) is the **major feature release**: `std/decimal` (16 exact decimal functions on `Decimal { mantissa, scale }`, scale `0..=18`, canonicalization, half-away-from-zero rounding, data error/overflow/division by zero ⇒ `Err`), binary HTTP multipart `http.parse_multipart_bytes`/`http.multipart_encode` (`MultipartPart`, raw bytes preserved), redirect-following GET bytes `http.get_resp_bytes_redirect`/`http.get_resp_bytes_redirect_timeout` (up to 5 redirects, returns final response for any status including 4xx/5xx/304, gunzip 2xx, sync H1/H2 + async), loop labels `ten: for/while/loop` + `break ten`/`continue ten` (static label checks, interpreter ≡ VM parity, `defer`/`scope` semantics preserved). **API-STD = 685/36** (`685 = 286 Result + 70 Option + 329 non-channel`); `API-CODES = 59`, `VBC1 = 2`, ABI v3, lock v4, `Value` 32B, 0 `unsafe`, no new Cargo dependency, no `vis migrate`; only tag `v0.91.0`, no `1.0.0`; see [`docs/vi/nang-cap-0.90-tinh-nang-0.91.md`](docs/vi/nang-cap-0.90-tinh-nang-0.91.md).

> Release note (previous release): **`v0.90.0`** (2026-12-26) is an **architecture & performance release extending the `bytes` fast path for compare/affix and ASCII case** (**no API/ABI/format change**, no `vis migrate`, tags only `v0.90.0`, not `1.0.0`): `bytes_contains_nhanh` adds `eq_ignore_ascii_case`/`strip_prefix`/`strip_suffix`/`remove_prefix`/`remove_suffix`, `coll_nhanh` adds `bytes.to_ascii_lowercase`/`to_ascii_uppercase` — argument evaluated once, exact stdlib semantics, removes two R5c `format!` + `Vec` args + dispatch; VM unchanged. A/B release binary (`taskset -c 3`, 21 pairs, `--interp --time --no-cache --unlimited-budget`): bytesaffix 293→148 ms (−49.49%, 145 ms), strreplace −3.57% (2 ms), collops +4.55% (3 ms), strmisc +2.11% (2 ms), strsplit −1.68% (3 ms), strlookup +1.35% (3 ms), listmap +1.17% (2 ms), bytesidx +0.89% (1 ms), bytesops 0.00%, strparse −1.32% (2 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts 0.00%, strends −1.82% (1 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 −1.11% (4 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +2.99% (2 ms), opt-bench −4.17% (1 ms), mapbench 0.00%, stdout matches. Invariants: `API-STD 665/35`, `API-CODES = 59`, `VBC1 = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ADR-043 dependency exception, pinned `rusqlite =0.37.0`; historical `v0.89.0 = 665/35`, `v0.88.0 = 665/35`; cache label `0.90.0+v090-2026-12-26-0.90-bytes-affix-case-fast-path`; non-goals no new API/no semantics change, soak 24h not run. See [`docs/vi/nang-cap-0.89-baffix-0.90.md`](docs/vi/nang-cap-0.89-baffix-0.90.md).

---

## 6. Keep learning & Documentation

- [`CHEAT-SHEET-ViScript.md`](CHEAT-SHEET-ViScript.md) - detailed lookup table ViScript ↔ Python ↔ Rust ↔ TS/JS.
- [`web/server/static/content/examples/`](web/server/static/content/examples/) - runnable examples: `xin-chao.vis`, `var-vong-lap.vis` (var/range), `ham.vis`, `danh-sach.vis`, `danh-sach-nang-cao.vis` (min_by/max_by/count/remove_at), `don-vi.vis`, `test.vis`, `bao-cao-lop.vis`, `cli-chao.vis`, `csv-join.vis`, `args-log.vis` (args+log+env), `toml-config.vis` (TOML+merge_patch), `tsv-report.vis` (CSV with TSV delimiter), `etl-sqlite.vis` (CSV→SQLite), `log-analyzer.vis` (regex captures), `version-gate.vis` (SemVer gate), `bao-cao-so.vis` (group_by + math), `json-cau-hinh.vis` (fs/JSON), `chuoi-unicode.vis` (Unicode scalar), `tong-hop.vis` (reduce + sort_desc + map.invert), `ten-tieng-viet.vis` (Vietnamese names with diacritics), `ban-ghi-with.vis` (type + with), `enum-match.vis` (enum/match), `ket-qua-result.vis` (Result + ?), `closure-ham-bac-cao.vis` (closure/set), `bat-dong-bo-async.vis` (async/await + spawn), `trait-impl.vis` (trait/impl), `dyn-trait.vis` (dyn Trait), `kenh-chan.vis` (chan), `duong-dan.vis` (path), `chuoi-bao-cao.vis` (str), `json-sua.vis` (JSON patch), `csv-tong-hop.vis` (CSV), `url-truy-van.vis` (URL), `thoi-gian.vis` (time), `bytes-bam.vis` (bytes/SHA-256/base64), `thong-ke.vis` (list/map), `mang-echo.vis` (net loopback), `tep-walk.vis` (fs walk/glob), `don-thu-muc.vis` (fs remove_dir/remove_all), `http-get.vis` (http client + mock), `sqlite-giao-dich.vis` (transaction + NULL). Table of contents by task: [`web/server/static/content/examples/README.md`](web/server/static/content/examples/README.md).
- [`docs/VISUP.md`](docs/VISUP.md) - full guide to installation, switching versions, signature verification and offline use with `visup`.
- [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) - comparison measurement results for ViScript (interp/VM) against Python 3 and Rust on 12 micro-benchmarks, including how to reproduce them.
- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) - public stable contract for `v0.91.0` (released 2026-12-30; SemVer `0.x`).
- [`docs/vi/nang-cap-0.16-len-0.17.md`](docs/vi/nang-cap-0.16-len-0.17.md) - upgrade guide for 0.16 → 0.17.0 (previous, 2026-12-25; Vietnamese; `http.request_bytes`/`http.request_bytes_timeout` sync H1/H2 + async reactor, `{status, headers, body: bytes}` map, `599/35` (historical); additive, no breaking changes).
- [`docs/vi/nang-cap-0.90-tinh-nang-0.91.md`](docs/vi/nang-cap-0.90-tinh-nang-0.91.md) - upgrade guide for 0.90 → 0.91.0 (2026-12-30; released; `std/decimal`, binary multipart, redirect-following GET bytes, loop labels; `API-STD 685/36`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.89-baffix-0.90.md`](docs/vi/nang-cap-0.89-baffix-0.90.md) - upgrade guide for 0.89 → 0.90.0 (2026-12-26; released; extended `bytes` fast path for `eq_ignore_ascii_case`/`strip_*`/`remove_*`/`to_ascii_*`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.88-replace-0.89.md`](docs/vi/nang-cap-0.88-replace-0.89.md) - upgrade guide for 0.88 → 0.89.0 (2026-12-26; previous release; two-argument `str.replace`/`replace_first`/`replace_last` fast path, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.87-coll-0.88.md`](docs/vi/nang-cap-0.87-coll-0.88.md) - upgrade guide for 0.87 → 0.88.0 (2026-12-26; previous release; no-argument fast path for `map.keys`/`values`, `list.reverse`, `bytes.hex`/`list`/`reverse`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.86-misc-0.87.md`](docs/vi/nang-cap-0.86-misc-0.87.md) - upgrade guide for 0.86 → 0.87.0 (2026-12-26; previous release; consolidated `str` fast path plus `split`/`trim_matches`/`lines`/`split_whitespace`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.85-split-0.86.md`](docs/vi/nang-cap-0.85-split-0.86.md) - upgrade guide for 0.85 → 0.86.0 (2026-12-26; previous release; extended `str` fast path for `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.84-str-0.85.md`](docs/vi/nang-cap-0.84-str-0.85.md) - upgrade guide for 0.84 → 0.85.0 (2026-12-26; previous release; extended single-argument `str` fast path for `find`/`rfind`/`count`/`strip_prefix`/`strip_suffix`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.83-lookup-0.84.md`](docs/vi/nang-cap-0.83-lookup-0.84.md) - upgrade guide for 0.83 → 0.84.0 (2026-12-26; previous release; one-argument `list`/`map`/`bytes` lookup fast path, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.82-bidx-0.83.md`](docs/vi/nang-cap-0.82-bidx-0.83.md) - upgrade guide for 0.82 → 0.83.0 (2026-12-26; previous release; extended `bytes` fast path for `index_of`/`count`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.81-bytes-0.82.md`](docs/vi/nang-cap-0.81-bytes-0.82.md) - upgrade guide for 0.81 → 0.82.0 (2026-12-26; previous release; fast single-argument `bytes` predicates, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.80-parse-0.81.md`](docs/vi/nang-cap-0.80-parse-0.81.md) - upgrade guide for 0.80 → 0.81.0 (2026-12-26; previous release; fast zero-argument `str.parse_int`/`str.parse_float`/`str.parse_bool`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.79-meta-0.80.md`](docs/vi/nang-cap-0.79-meta-0.80.md) - upgrade guide for 0.79 → 0.80.0 (2026-12-26; previous release; fast zero-argument `str.byte_len`/`str.char_count`/`str.reverse`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.78-upper-0.79.md`](docs/vi/nang-cap-0.78-upper-0.79.md) - upgrade guide for 0.78 → 0.79.0 (2026-12-26; previous release; fast zero-argument `str.upper`/`str.lower`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.77-trim-0.78.md`](docs/vi/nang-cap-0.77-trim-0.78.md) - upgrade guide for 0.77 → 0.78.0 (2026-12-26; previous release; fast zero-argument `str.trim`/`trim_start`/`trim_end`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.76-pred-0.77.md`](docs/vi/nang-cap-0.76-pred-0.77.md) - upgrade guide for 0.76 → 0.77.0 (2026-12-26; previous release; fast zero-argument `str` predicates, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.75-isascii-0.76.md`](docs/vi/nang-cap-0.75-isascii-0.76.md) - upgrade guide for 0.75 → 0.76.0 (2026-12-26; previous release; fast zero-argument `str.is_ascii()`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.74-prefix-0.75.md`](docs/vi/nang-cap-0.74-prefix-0.75.md) - upgrade guide for 0.74 → 0.75.0 (2026-12-26; previous release; fast single-argument `str.starts_with`/`ends_with`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.73-contains-0.74.md`](docs/vi/nang-cap-0.73-contains-0.74.md) - upgrade guide for 0.73 → 0.74.0 (2026-12-26; previous release; fast single-argument `str.contains(sub)`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.72-std-lookup-0.73.md`](docs/vi/nang-cap-0.72-std-lookup-0.73.md) - upgrade guide for 0.72 → 0.73.0 (2026-12-26; previous release; O(1) `sig_of(std/*)` via `StdId::from_name`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.71-set-add-0.72.md`](docs/vi/nang-cap-0.71-set-add-0.72.md) - upgrade guide for 0.71 → 0.72.0 (2026-12-26; previous release; fast single-argument `set.add(v)`/`set.remove(v)`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.70-push-0.71.md`](docs/vi/nang-cap-0.70-push-0.71.md) - upgrade guide for 0.70 → 0.71.0 (2026-12-26; previous release; fast single-argument `list.push(v)`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.69-pool-0.70.md`](docs/vi/nang-cap-0.69-pool-0.70.md) - upgrade guide for 0.69 → 0.70.0 (2026-12-26; previous release; temporary `Vec` pool for `call_hfn_than`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.68-set-0.69.md`](docs/vi/nang-cap-0.68-set-0.69.md) - upgrade guide for 0.68 → 0.69.0 (2026-12-26; previous release; fast `set.union/intersect/diff` single-argument + shared `set` helper, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.67-len-0.68.md`](docs/vi/nang-cap-0.67-len-0.68.md) - upgrade guide for 0.67 → 0.68.0 (2026-12-26; previous release; fast single-argument `set.has(k)`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.66-len-0.67.md`](docs/vi/nang-cap-0.66-len-0.67.md) - upgrade guide for 0.66 → 0.67.0 (2026-12-26; previous release; fast zero-argument `.is_empty()`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.65-len-0.66.md`](docs/vi/nang-cap-0.65-len-0.66.md) - upgrade guide for 0.65 → 0.66.0 (2026-12-26; previous release; fast `.len()` for ASCII strings, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.64-len-0.65.md`](docs/vi/nang-cap-0.64-len-0.65.md) - upgrade guide for 0.64 → 0.65.0 (2026-12-26; previous release; fast single-argument `map.get`/`has`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.63-len-0.64.md`](docs/vi/nang-cap-0.63-len-0.64.md) - upgrade guide for 0.63 → 0.64.0 (2026-12-26; previous release; fast zero-argument `.len()` method calls, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.62-len-0.63.md`](docs/vi/nang-cap-0.62-len-0.63.md) - upgrade guide for 0.62 → 0.63.0 (2026-12-26; previous release; fast compound assignment `x += rhs` on simple variables, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.61-len-0.62.md`](docs/vi/nang-cap-0.61-len-0.62.md) - upgrade guide for 0.61 → 0.62.0 (2026-12-26; previous release; fast decimal integer literal path + no temp allocation for floats without `_`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.60-len-0.61.md`](docs/vi/nang-cap-0.60-len-0.61.md) - upgrade guide for 0.60 → 0.61.0 (2026-12-26; previous release; direct env-slot `xs[i]=v`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.59-len-0.60.md`](docs/vi/nang-cap-0.59-len-0.60.md) - upgrade guide for 0.59 → 0.60.0 (2026-12-26; previous release; O(1) capacity `HExpr::Interp`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.58-len-0.59.md`](docs/vi/nang-cap-0.58-len-0.59.md) - upgrade guide for 0.58 → 0.59.0 (2026-12-26; previous release; int comparison + `%` fast path, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.57-len-0.58.md`](docs/vi/nang-cap-0.57-len-0.58.md) - upgrade guide for 0.57 → 0.58.0 (2026-12-26; previous release; preallocated `HExpr::Interp` buffer, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.56-len-0.57.md`](docs/vi/nang-cap-0.56-len-0.57.md) - upgrade guide for 0.56 → 0.57.0 (2026-12-26; previous release; inline `worker_tick` guard + `worker_tick_cham`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.55-len-0.56.md`](docs/vi/nang-cap-0.55-len-0.56.md) - upgrade guide for 0.55 → 0.56.0 (2026-12-26; previous release; split `charge` inline fast path + `charge_cham`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.54-len-0.55.md`](docs/vi/nang-cap-0.54-len-0.55.md) - upgrade guide for 0.54 → 0.55.0 (2026-12-26; previous release; skip `charge` when budget is off, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.53-len-0.54.md`](docs/vi/nang-cap-0.53-len-0.54.md) - upgrade guide for 0.53 → 0.54.0 (2026-12-26; previous release; `x = x + rhs` fast path, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.52-len-0.53.md`](docs/vi/nang-cap-0.52-len-0.53.md) - upgrade guide for 0.52 → 0.53.0 (2026-12-26; previous release; architecture & performance assign-var fast path + inline value-ops, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.51-len-0.52.md`](docs/vi/nang-cap-0.51-len-0.52.md) - upgrade guide for 0.51 → 0.52.0 (2026-12-26; previous release; architecture & performance int op int fast path in `HExpr::Bin`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.50-len-0.51.md`](docs/vi/nang-cap-0.50-len-0.51.md) - upgrade guide for 0.50 → 0.51.0 (2026-12-26; previous release; architecture & performance assign_depth fast path, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.49-len-0.50.md`](docs/vi/nang-cap-0.49-len-0.50.md) - upgrade guide for 0.49 → 0.50.0 (2026-12-26; previous release; architecture & performance FNV hashing for interpreter internal symbol tables, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.48-len-0.49.md`](docs/vi/nang-cap-0.48-len-0.49.md) - upgrade guide for 0.48 → 0.49.0 (2026-12-26; previous release; architecture & performance interpreter hot path, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.47-len-0.48.md`](docs/vi/nang-cap-0.47-len-0.48.md) - upgrade guide for 0.47 → 0.48.0 (2026-12-26; previous release; architecture & performance disabled-budget fast path, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.46-len-0.47.md`](docs/vi/nang-cap-0.46-len-0.47.md) - upgrade guide for 0.46 → 0.47.0 (2026-12-26; previous release; architecture & performance FNV hashing for the interpreter `EnvMap`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.45-len-0.46.md`](docs/vi/nang-cap-0.45-len-0.46.md) - upgrade guide for 0.45 → 0.46.0 (2026-12-26; previous release; architecture & performance Show/JSON formatting without temporary allocations, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.44-len-0.45.md`](docs/vi/nang-cap-0.44-len-0.45.md) - upgrade guide for 0.44 → 0.45.0 (2026-12-26; previous release; architecture & performance interpolation `show_into`, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.43-len-0.44.md`](docs/vi/nang-cap-0.43-len-0.44.md) - upgrade guide for 0.43 → 0.44.0 (2026-12-26; previous release; architecture & performance `stream_pull` refactor, `API-STD 665/35` unchanged; no breaking changes).
- [`docs/vi/nang-cap-0.42-len-0.43.md`](docs/vi/nang-cap-0.42-len-0.43.md) - upgrade guide for 0.42 → 0.43.0 (2026-12-26; previous release; `bytes.chunks_exact`/`bytes.rchunks`, `API-STD 665/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.41-len-0.42.md`](docs/vi/nang-cap-0.41-len-0.42.md) - upgrade guide for 0.41 → 0.42.0 (2026-12-26; previous release; `bytes.chunks`/`bytes.windows`, `API-STD 663/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.40-len-0.41.md`](docs/vi/nang-cap-0.40-len-0.41.md) - upgrade guide for 0.40 → 0.41.0 (2026-12-26; previous release; `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` binary, `API-STD 661/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.39-len-0.40.md`](docs/vi/nang-cap-0.39-len-0.40.md) - upgrade guide for 0.39 → 0.40.0 (previous release, 2026-12-26; `bytes.is_empty`/`repeat`/`reverse` binary, `API-STD 657/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.38-len-0.39.md`](docs/vi/nang-cap-0.38-len-0.39.md) - upgrade guide for 0.38 → 0.39.0 (previous release, 2026-12-25; `bytes.is_ascii_*` ASCII class binary, `API-STD 654/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.37-len-0.38.md`](docs/vi/nang-cap-0.37-len-0.38.md) - upgrade guide for 0.37 → 0.38.0 (previous release, 2026-12-25; `bytes.is_ascii*` binary, `API-STD 648/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.36-len-0.37.md`](docs/vi/nang-cap-0.36-len-0.37.md) - upgrade guide for 0.36 → 0.37.0 (previous release, 2026-12-25; `bytes.split_terminator` binary, `API-STD 643/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.35-len-0.36.md`](docs/vi/nang-cap-0.35-len-0.36.md) - upgrade guide for 0.35 → 0.36.0 (previous release, 2026-12-25; `bytes.split_inclusive` binary, `API-STD 642/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.34-len-0.35.md`](docs/vi/nang-cap-0.34-len-0.35.md) - upgrade guide for 0.34 → 0.35.0 (previous release, 2026-12-25; `bytes.rsplitn` binary, `API-STD 641/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.33-len-0.34.md`](docs/vi/nang-cap-0.33-len-0.34.md) - upgrade guide for 0.33 → 0.34.0 (previous release, 2026-12-25; `bytes.count_ignore_ascii_case` binary, `API-STD 640/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.32-len-0.33.md`](docs/vi/nang-cap-0.32-len-0.33.md) - upgrade guide for 0.32 → 0.33.0 (previous release, 2026-12-25; `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case` binary, `API-STD 639/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.31-len-0.32.md`](docs/vi/nang-cap-0.31-len-0.32.md) - upgrade guide for 0.31 → 0.32.0 (previous, 2026-12-25; `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` binary, `API-STD 637/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.30-len-0.31.md`](docs/vi/nang-cap-0.30-len-0.31.md) - upgrade guide for 0.30 → 0.31.0 (previous, 2026-12-25; `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` binary, `API-STD 635/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.29-len-0.30.md`](docs/vi/nang-cap-0.29-len-0.30.md) - upgrade guide for 0.29 → 0.30.0 (previous, 2026-12-25; `bytes.splitn`/`bytes.replace_n` binary, `API-STD 632/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.28-len-0.29.md`](docs/vi/nang-cap-0.28-len-0.29.md) - upgrade guide for 0.28 → 0.29.0 (previous, 2026-12-25; `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end` binary, `API-STD 630/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.27-len-0.28.md`](docs/vi/nang-cap-0.27-len-0.28.md) - upgrade guide for 0.27 → 0.28.0 (previous release, 2026-12-25; `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches` binary, `API-STD 627/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.26-len-0.27.md`](docs/vi/nang-cap-0.26-len-0.27.md) - upgrade guide for 0.26 → 0.27.0 (previous release, 2026-12-25; `bytes.last_index_of`/`contains`/`count` binary, `API-STD 624/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.25-len-0.26.md`](docs/vi/nang-cap-0.25-len-0.26.md) - upgrade guide for 0.25 → 0.26.0 (previous release, 2026-12-25; `bytes.trim`/`trim_start`/`trim_end` binary, `API-STD 621/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.24-len-0.25.md`](docs/vi/nang-cap-0.24-len-0.25.md) - upgrade guide for 0.24 → 0.25.0 (previous release, 2026-12-25; `bytes.rsplit`/`replace_first`/`replace_last` binary, `API-STD 618/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.23-len-0.24.md`](docs/vi/nang-cap-0.23-len-0.24.md) - upgrade guide for 0.23 → 0.24.0 (previous, 2026-12-25; `bytes.join`/`split_once`/`rsplit_once` binary, `API-STD 615/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.22-len-0.23.md`](docs/vi/nang-cap-0.22-len-0.23.md) - upgrade guide for 0.22 → 0.23.0 (previous, 2026-12-25; `bytes.split`/`bytes.replace` binary, `API-STD 612/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.21-len-0.22.md`](docs/vi/nang-cap-0.21-len-0.22.md) - upgrade guide for 0.21 → 0.22.0 (previous, 2026-12-25; `base64.encode_url_str`/`decode_url_str` URL-safe no-padding for `str`, strict UTF-8, `API-STD 610/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.20-len-0.21.md`](docs/vi/nang-cap-0.20-len-0.21.md) - upgrade guide for 0.20 → 0.21.0 (previous, 2026-12-25; `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` level 0..=9, `API-STD 608/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.19-len-0.20.md`](docs/vi/nang-cap-0.19-len-0.20.md) - upgrade guide for 0.19 → 0.20.0 (previous, 2026-12-25; `compress.deflate_encode`/`deflate_decode` raw DEFLATE RFC 1951, `API-STD 605/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.18-len-0.19.md`](docs/vi/nang-cap-0.18-len-0.19.md) - upgrade guide for 0.18 → 0.19.0 (previous, 2026-12-25; `base64.encode_url_bytes`/`decode_url_bytes`, base64/hex encode optimizations, `API-STD 603/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.17-len-0.18.md`](docs/vi/nang-cap-0.17-len-0.18.md) - upgrade guide for 0.17 → 0.18.0 (previous, 2026-12-25; Vietnamese; `http.get_resp_bytes`/`get_resp_bytes_timeout` binary GET status+headers+body, `base64` decode lookup speedup −76%, `601/35`; additive, no breaking changes).
- [`docs/vi/nang-cap-0.15-len-0.16.md`](docs/vi/nang-cap-0.15-len-0.16.md) - previous upgrade guide 0.15 → 0.16.0 (2026-12-25; `http.get_bytes*` sync+async, `http.parse_multipart` (`filename*`/obs-fold/CTL), json/toml/stream optimizations, INI fixes, lint `--fix` L003, freeze-constant checks, fuzzing/soak; additive, no breaking changes).
- [`docs/vi/nang-cap-0.14-len-0.15.md`](docs/vi/nang-cap-0.14-len-0.15.md) - previous upgrade guide 0.14 → 0.15.0 (2026-12-21; `select:`, `Error.kind`/`code`, 26 `std/sync` functions, HTTP SSE/drain, signals/cancellation, plugin stress, wasm; additive, no breaking changes).
- [`docs/vi/nang-cap-0.13-len-0.14.md`](docs/vi/nang-cap-0.13-len-0.14.md) - upgrade guide for 0.13 → 0.14.0 (released 2026-12-19; Vietnamese; 7 first-class time types, 63 `std/time` functions, `v0.14.0: 565/34`, DST gap/fold, IANA tzdb + embedded 33-zone fallback, method sugar, TOML local date-time; additive, no breaking changes).
- [`docs/vi/nang-cap-0.12-len-0.13.md`](docs/vi/nang-cap-0.12-len-0.13.md) - historical: upgrade guide for 0.12 → 0.13.0 (released 2026-12-19; real `ref[T]`/`weak[T]`, `defer`, API-STD 502/34, `vis lint`, JUnit/SARIF/snapshot, REPL/LSP auto-import, plugin ABI v3, `cap[Env]`/`cap[Term]` enforcement, IANA/DST `std/time`, lazy stream adapters, `Default`/`Ord`/`Hash` derives, and `vis run --profile`).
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

- `crates/` - 24 Rust crates in the main workspace (`0.91.0` released 2026-12-30), 5-layer DAG architecture, 0 `unsafe`.
- `vis-host-wasm/` - independent workspace for the WASI runner (`wasm32-wasip1`).
- `bin/` - development and release toolset (`vis`, `vis-dev`, `vis-release`, `vis-targets`, …).
- `docs/`, `web/server/static/content/examples/`, `test/`, `editors/vscode/` - specifications, examples, test suite and the VS Code extension.

Before submitting a PR, run the mandatory gate `./vis-dev gate --fast` and read [`CONTRIBUTING.md`](CONTRIBUTING.md) together with [`AGENTS.md`](AGENTS.md). The ViScript code blocks in the README use the fence `python title="ViScript"` so that GitHub can temporarily syntax-highlight them (see [`infra/linguist/`](infra/linguist/)) and are automatically checked by `python3 test/readme-examples.py`.

## License

Source code is released under the dual license **MIT OR Apache-2.0**.

The logo, wordmark and brand assets in [`resources/brand/`](resources/brand/) are **not** covered by those two licenses - see [`TRADEMARKS.md`](TRADEMARKS.md).
