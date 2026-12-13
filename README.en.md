<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
<p align="center">
  <img src="resources/brand/viscript-icon.svg" alt="ViScript" width="104" height="104">
</p>

**Tiếng Việt** · [English](README.en.md) · [日本語](README.ja.md)

# ViScript

**A modern, safe programming language that is easy to use right away — Python-like concise syntax, Rust-like static type checking, with support for naming and error diagnostics in Vietnamese.**

Version: **`v0.5.0`** · current public release [`v0.5.0`](https://github.com/vifast-oss/ViScript/releases/tag/v0.5.0) · No pointers, no `unsafe`, no class inheritance · Run with a single `vis run` command.

Try it right now on the web (playground, REPL, mini-game and a 20-lesson tour): <https://viscript.vifast.org/> · Download the latest release at [GitHub Releases](https://github.com/vifast-oss/ViScript/releases/latest).

---

## 1. Installation

The fastest way is to install the version manager **`visup`** — it automatically downloads the official release, performs mandatory SHA-256 verification and installs the `vis` command (no need to install Rust or compile it yourself).

### Linux and macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

The installer automatically installs `visup`, downloads the latest toolchain from the stable channel and sets it as the default.
Open a new terminal to pick up the new `PATH` (the installer has already written it to `~/.profile`/`~/.bashrc`/`~/.zshrc`),
or add `export PATH="$HOME/.visup/bin:$PATH"` for the current terminal. Run the exact same one-liner
above at any time to update both `visup` and the toolchain.

### Windows (PowerShell)

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

*(Reopen PowerShell after running `install.ps1` to pick up the new `PATH`, or add `$env:USERPROFILE\.visup\bin` to `PATH`. Run the two lines above again to update.)*

> **New to ViScript?** Read [Quick start](docs/getting-started.md) — 5 minutes from installation
> to your first program, with an exit-code table and the real limitations you need to know.

### Checking after installation

```sh
vis --version     # vis 0.5.0
visup --version   # visup 0.5.0
```

### VS Code extension (optional)

Download the `viscript-0.5.0.vsix` file from [GitHub Release `v0.5.0`](https://github.com/vifast-oss/ViScript/releases/tag/v0.5.0) and install it to get syntax highlighting, autocompletion (including after `.`), go to definition and instant error reporting via `vis lsp`:

```sh
code --install-extension viscript-0.5.0.vsix
```

> **Offline installation or downloading the binary directly:** see the release assets at [GitHub Release `v0.5.0`](https://github.com/vifast-oss/ViScript/releases/tag/v0.5.0), the guide [`docs/VISUP.md`](docs/VISUP.md), or [Building from source](#building-from-source). The macOS binary is not yet officially signed by Apple; if Gatekeeper blocks it when downloaded through a browser, remove the quarantine with `xattr -d com.apple.quarantine <path-to-vis>`.

---

## 2. Get started in 60 seconds

### Option 1 — Run a `.vis` file right away

Create the file `chao.vis`:

```python title="ViScript"
let ten = "ViScript"
print("Xin chào, {ten}!")
```

Run:

```sh
vis run chao.vis
```

```text
Xin chào, ViScript!
```

### Option 2 — Try it directly in the REPL

```sh
vis repl
```

Type an expression to run it immediately; use `:type <expression>` to see its type, `:help` to see the commands, `:quit` to exit.

**Try it in the browser, no installation needed**: build the playground package with
`bin/vis-web-build --apply` and then open `web/dist/` in a browser (the playground runs
WASM right inside the tab, with built-in lessons in [`web/examples.json`](web/examples.json)).

### Option 3 — Create a complete project

```sh
vis new ung-dung
cd ung-dung
vis run main.vis      # chạy chương trình
vis check main.vis    # kiểm tra cú pháp và kiểu mà không chạy
vis test              # chạy bộ kiểm thử
vis fmt --write .     # chuẩn hoá định dạng mã nguồn
```

---

## 3. Everyday usage guide

### Passing command-line arguments

Pass arguments to the program after `--` and receive them via `main(args: list[str])`:

```python title="ViScript"
fn main(args: list[str]):
    let ten = args.get(0) ?? "bạn"
    print("Xin chào, {ten}!")
```

```sh
vis run chao.vis -- Minh
vis chao.vis -- Minh            # tự định tuyến: tương đương `vis run chao.vis -- Minh`
```

### Running a snippet of code quickly

`vis run -e '<code>'` runs inline source code, with no need to create a file and no bytecode caching:

```sh
vis run -e 'print("Xin chào, ViScript!")'
vis run --interp -e 'print(1 + 2)'   # engine thông dịch HIR (tham chiếu/debug)
```

The first `#!...` line in a script file is ignored like a `#` comment, so you can use a shebang:

```python title="ViScript"
#!/usr/bin/env vis
fn main():
    print("chạy trực tiếp")
```

```sh
chmod +x chao.vis
./chao.vis
```

### Bytecode VM (default) and `--interp`

By default `vis run`/`vis test` run on the **bytecode VM** (4–19× faster than the interpreter engine, automatically caching bytecode for the next run). Add `--interp` to run with the HIR interpreter (the reference/debug engine); `--vm` is still accepted for compatibility with old scripts:

```sh
vis run chao.vis
vis run --interp chao.vis   # engine tham chiếu (chậm hơn)
```

### Safe file read/write with `cap[...]` permissions

From `v0.1.0`, ViScript **enables permission protection by default (`--strict-caps`)**: a program cannot arbitrarily read/write files or call the network if it has not declared the `cap[...]` permission on `main`:

```python title="ViScript"
use std.fs

fn main(du_lieu: cap[Dir] @ p"./data") -> Result[(), Error]:
    let noi_dung = fs.read("./data/ghi-chu.txt")?
    print(noi_dung)
    Ok(())
```

Run it when `./data/ghi-chu.txt` already exists, or widen the permission root `du_lieu` with `--grant`
(here `.`, so the path `./data/...` in the code still lies inside the cap):

```sh
vis run doc.vis
vis run doc.vis --grant du_lieu=.
```

- To check what permissions a program requires before running it: `vis run --dry doc.vis`.
- To temporarily disable the permission-checking mechanism when writing quick test scripts: add `--no-strict-caps` (or `--audit-caps` to only print warnings).
- On Linux, add `--sandbox` to enable the filesystem isolation layer using the Linux kernel's Landlock.

### Understanding and fixing errors instantly

Every compile-time or runtime error has a clear `VSxxxx` code:

```text
bai.vis:3:7: error VS0414: toán tử `+`: `str` và `int` không cùng kiểu/đơn vị
```

Look up a detailed explanation (supports Vietnamese, English, 日本語):

```sh
vis explain VS0412
vis explain --lang en VS0412
vis explain --list
```

### Package management (`vis pkg`) & version management (`visup`)

```sh
vis pkg add <ten>@<phien-ban>   # thêm gói vào dự án
vis pkg lock                    # giải phụ thuộc MVS từ vis.toml và ghi vis.lock v3
vis pkg install                 # cài lại đúng phiên bản từ vis.lock (ngoại tuyến)
vis pkg tree                    # xem cây phụ thuộc
vis pkg verify                  # kiểm tra toàn vẹn vis.lock ↔ store ↔ .vis/pkg

visup show                      # xem phiên bản vis đang dùng
visup toolchain list            # liệt kê các phiên bản đã cài
```

### Summary of commonly used commands

| Command | Purpose |
|---|---|
| `vis run [flags] <file.vis> [-- args…]` | Run a program (default **VM**; `-e <code>`, `--interp`, `--stdin`, `--time`, `--grant`, `--dry`, `--sandbox`, `--workers N`) |
| `vis <file.vis\|.vish\|.visb> [-- args…]` | Auto-routes like `vis run` |
| `vis check [--stdin] [--json] <files…>` | Check syntax and types without running |
| `vis test [--vm\|--interp] [--filter <name>] [path]` | Run `test fn` functions and the fixture suite (default **VM**) |
| `vis fmt [--write\|--check [--diff\|--stat\|--json\|--list]] <file\|directory>` | Format source code (supports `--normalize-space`) |
| `vis new <directory> [--template bin\|lib\|http\|cli\|etl]` | Quickly create a sample project structure |
| `vis watch [--once] <check\|run\|test> <file> [-- args…]` | Automatically re-run when a file changes (polling, debounce) |
| `vis bundle <file.vis> [-o out.visb] [--force]` | Bundle the entire module graph into a single `.visb` file |
| `vis repl` | Open a line-by-line interactive runtime environment |
| `vis explain [--lang vi\|en\|ja] <VSxxxx>` | Explain an error code in detail |
| `vis doc <path> [--public-only]` | Generate Markdown/JSON documentation from `##` doc comments |
| `vis pkg <command>` | Manage packages (`add`, `lock`, `install`, `update`, `list`, `tree`, `verify`, `remove`, `gc`) |
| `vis cache [--path\|--clear]` | View or clear the bytecode cache |
| `vis version [--json]` | Print the `vis`/toolchain version (JSON for CI) |
| `vis plugin check\|run <plugin.wasm>` | Check/run a WASI plugin |
| `vis lsp --stdio` | Start the Language Server for editors |
| `vis doctor [--json]` | Check environment information & build features |

---

## 4. Learn the syntax in 5 minutes

Every snippet below is a complete ViScript program (automatically checked by `test/readme-examples.py`) — copy it into a `.vis` file and run `vis run`.

### Variables (`let`, `var`), functions and conditionals

```python title="ViScript"
let ten = "Minh"      # let: bất biến (không gán lại được)
var tuoi = 17         # var: có thể thay đổi
tuoi += 1

fn xep_loai(diem: float) -> str:
    if diem >= 8.0:
        "Giỏi"
    elif diem >= 6.5:
        "Khá"
    else:
        "Cần cố gắng"

print("Chào {ten} ({tuoi} tuổi) — {xep_loai(8.5)}")
```

```text
Chào Minh (18 tuổi) — Giỏi
```

> The last line in a function body automatically is the return value (no `return` needed). Indent with 4 spaces.

### Loops, lists, `set`, `map` and `stream`

```python title="ViScript"
for i in 0..3:
    print("lần {i}")

let ds = [1, 2, 3, 4]
print(ds.map(x => x * 2))
print(ds.filter(x => x > 2).sum())

let tap = set{1, 2, 2, 3}
print(tap.len(), tap.has(2))

let diem = {"An": 8.5, "Bình": 7.0}
print(diem["An"], diem.keys())

# stream[T] xử lý kéo lười (không tạo danh sách trung gian)
let kq = ds.stream().filter(x => x % 2 == 0).map(x => x * 10).collect()
print(kq)
```

```text
lần 0
lần 1
lần 2
[2, 4, 6, 8]
7
3 true
8.5 [An, Bình]
[20, 40]
```

> `0..3` is `0, 1, 2`; to include `3` as well, write `0..=3`.

### Records (`type`), `enum`, `match` and `trait` / `dyn Trait`

```python title="ViScript"
type HocSinh:
    ten: str
    diem: float = 0.0

enum Hinh:
    Tron(r: float)
    Vuong(canh: float)

fn dien_tich(h: Hinh) -> float:
    match h:
        Hinh.Tron(r): 3.14 * r * r
        Hinh.Vuong(c): c * c

trait Hien:
    fn hien(self) -> str

impl Hien for HocSinh:
    fn hien(self) -> str:
        "{self.ten}: {self.diem}"

let hs = HocSinh(ten: "An", diem: 8.5)
let hs2 = hs with diem: 9.0
let muc: list[dyn Hien] = [hs, hs2]
for x in muc:
    print(x.hien())
print(dien_tich(Hinh.Tron(2.0)))
```

```text
An: 8.5
An: 9
12.56
```

> There is no `class` or inheritance. `with` creates a new record without modifying the old one; `match` must cover every branch.

### Optional values (`T?`) and error handling (`Result`)

```python title="ViScript"
fn chia(a: int, b: int) -> Result[int, str]:
    if b == 0:
        return Err("chia cho 0")
    Ok(a // b)

fn main():
    let ds = [10, 20, 30]
    let o = ds.get(1)            # Some(20)
    if let Some(v) = o:
        print("có {v}")
    print(ds[9]? ?? -1)          # chỉ số an toàn trả T?, mặc định -1

    print(chia(10, 2))
    print(chia(10, 0))

    let r = chia(10, 0)
    let kq = r else err:
        print("lỗi: {err}")
        return
    print(kq)
```

```text
có 20
-1
Ok(5)
Err(chia cho 0)
lỗi: chia cho 0
```

> `/` always returns `float` (`7 / 2 == 3.5`); `//` is integer division (`7 // 2 == 3`). Use `int(x)` / `float(x)` to coerce numeric types, or `str.parse_int` / `str.parse_float` for strings.

### Built-in measurement units & JSON

```python title="ViScript"
use std.json

type Khoan:
    ten: str
    so_tien: int

print(1kb + 1kib)     # dung lượng: cộng sai đơn vị (vd 1kb + 1h) là lỗi biên dịch
print(2h + 30m)       # thời lượng

let k = Khoan(ten: "Sách", so_tien: 80000)
let chuoi = json.encode(k) else err:
    print("lỗi mã hoá: {err}")
    return
print(chuoi)
print(json.decode(chuoi))
```

```text
2.02kb
2h30m
{"ten":"Sách","so_tien":80000}
Ok(Obj({"ten": Str(Sách), "so_tien": Num(80000)}))
```

### Concurrency with `async`, `spawn` and `chan` channels

```python title="ViScript"
async fn gui(c: Chan[int], v: int) -> ():
    let _ = c.send(v)

fn main():
    let c = chan[int](0)        # kênh rendezvous (không đệm)
    let w = spawn gui(c, 42)
    let nhan = c.recv() ?? 0
    let _ = await w
    print(nhan)
```

```text
42
```

### Writing tests right in the file

```python title="ViScript"
fn cong(a: int, b: int) -> int:
    a + b

test fn cong_so_duong():
    assert cong(1, 2) == 3

test fn cong_so_am():
    assert cong(-1, -2) == -3
```

Run `vis test cong.vis`:

```text
TAP version 13
1..2
ok 1 - cong_so_duong
ok 2 - cong_so_am
```

### Quick notes for newcomers

| Commonly confused | The correct way in ViScript |
|---|---|
| Reassigning a `let` variable | `let` is immutable; to change the value, use `var` |
| `1 < x < 10` | Write it explicitly: `1 < x and x < 10` |
| `7 / 2` yields an integer | `/` always yields `float` (`3.5`); use `//` for integer division (`3`) |
| `ds[9]` out of range | Use `ds[9]?` or `ds.get(9)`, which return `T?` instead of trapping |
| A `match` missing a branch | You must list every branch, or add `_` |
| File access reports `VS0604` | `--strict-caps` is on by default — declare `cap[Dir]` on `main`, or use `--no-strict-caps` for quick trials |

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
| String formatting | `"Chào {ten}, {x:.2}"` | `f"Chào {ten}, {x:.2f}"` | `format!("Chào {ten}, {x:.2}")` |

---

## 5. Supported platforms & Standard library

| Platform | Support level (`v0.5.0`) |
|---|---|
| **Linux `x86_64`** | **Tier 1** — `.tar.gz` package, `visup`, Landlock `--sandbox` available |
| **Windows `x86_64`** | **Tier 1** — `.zip` package, `visup.exe` available (path-based permission checking `FsGuard`, no Landlock); CSPRNG `crypto.*` has no host yet, traps with `VS0604` |
| **macOS `arm64` and `x86_64`** | **Tier 1** — `.tar.gz` package, `visup` available (no Landlock; the x86_64 build has been smoke-tested via Rosetta) |
| **WASI (`wasm32-wasip1`)** | Runner with preopen scope (`vis-host-wasm`) |

**Standard library (`API-STD = 419` on `main` after `ST-793/VD-827` (`list.min_max`, `map.values_sorted`), 27 modules; the `v0.4.0` release froze it at 318):** `std.fs` (including read_json/write_json/write_lines, remove_dir/remove_all, `modified`, `copy_all`, `replace`), `std.path`, `std.str` (including `parse_int_or`/`parse_float_or`/`parse_bool_or`, `remove_prefix`/`remove_suffix`, `slice` by Unicode scalar, Unicode `is_alphabetic`, `escape_html`), `std.list` (including `insert`/`dedup`/`sum_by`/`take_last`/`drop_last`/`repeat`/`split_at`; frequency/group_by/partition + sort_desc/sort_by_desc + reduce + `slice` + `first`/`last`/`stdev`/`count`/`take_while`, `std.map` (including insert/invert/filter/get/from_entries), `std.json` (including `decode_lines`/`encode_lines` NDJSON), `std.time` (UTC ISO-8601 + customizable `format`, sync-only `sleep_ms`, `parse_duration`/`format_duration`, `parse_with`, `weekday`/`add_days`/`parts`), `std.crypto` (SHA-256/SHA-512, HMAC-SHA256/512, `ct_eq`, hex, `random_bytes`/`random_token`/`uuid_v4`; the three random functions are only available on Unix hosts, on Windows they trap with `VS0604`), `std.hash` (CRC-32 IEEE), `std.net`, `std.http` (HTTP/1.1 keep-alive & HTTP/2, TLS, `gzip`, `request`/`post`/`put`/`patch`/`delete`, `HttpResp`, `serve`/`serve_once`/`resp`/`json`, `get_json`/`get_json_timeout`), `std.sqlite` (including `as_int`/`as_str`/`as_float`, `row_maps`), `std.math` (pure f64/i64; gcd/lcm/is_prime; signum/is_finite; atan/cbrt/tanh; `min_int`/`max_int`/`clamp_int`/`signum_int`), `std.base64` (standard + URL-safe), `std.env` (get/has/vars/os/arch/home_dir/temp_dir/get_or/require/parse), `std.io` (eprint/eprintln/is_tty/read_stdin), `std.rand` (seeded/int/float/bool/bytes/uuid/choice/shuffle; deterministic PRNG, not CSPRNG), `std.url` (encode/decode/parse/parse_query/build_query/join), `std.csv` (parse/encode RFC 4180, `column_index`/`column`/`records`/`encode_records` + `parse_with`/`encode_with` with a custom delimiter), `std.regex` (is_valid/is_match/find/find_all/group/replace_first/replace_all/split/captures/captures_all/escape via `regex-lite`), `std.proc` (run/run_with for external programs, argv-only, mapping stdout/stderr/code/ok; `run_with` additionally sets cwd + env; `pid`/`exit`), `std.bytes` (len/slice/concat/from_str/from_list/from_hex/to_str/hex/list/starts_with/ends_with/index_of on the real `bytes` type; Python-style `slice`, strict UTF-8 `to_str`), `std.json` helper (`get_path/as_str/as_int/as_float/as_bool/as_list/as_map/is_null/pointer/merge_patch` + `get_path_str/int/bool/float/list/map` + `set_path`/`remove_path`/`set_pointer`/`remove_pointer` and typed `pointer_str/int/bool/float`), `std.toml` (decode/encode subset: tables, dotted keys, arrays of tables, string/number/array/inline table; date/time not yet supported), `std.args` (parse/help: spec `long|short:kind=default`, returns a `Json` tree; supports `--`, `--k=v`, `-sV`, combining short flags), `std.log` (debug/info/warn/error/with_fields; filtered by `VIS_LOG_LEVEL`, `VIS_LOG_FORMAT=text|json`, writes to stderr, no timestamp), `std.ini` (parse/encode flat INI `section.key`, `;`/`#` comments, quotes + escapes), `std.semver` (is_valid/compare for SemVer 2.0.0; `compare` ignores build metadata).

---

## 6. Keep learning & Documentation

- [`CHEAT-SHEET-ViScript.md`](CHEAT-SHEET-ViScript.md) — detailed lookup table ViScript ↔ Python ↔ Rust ↔ TS/JS.
- [`vi-du/`](vi-du/) — runnable examples: `xin-chao.vis`, `ham.vis`, `danh-sach.vis`, `danh-sach-nang-cao.vis` (min_by/max_by/count/remove_at), `don-vi.vis`, `test.vis`, `bao-cao-lop.vis`, `cli-chao.vis`, `csv-join.vis`, `args-log.vis` (args+log+env), `toml-config.vis` (TOML+merge_patch), `tsv-report.vis` (CSV with TSV delimiter), `etl-sqlite.vis` (CSV→SQLite), `log-analyzer.vis` (regex captures), `version-gate.vis` (SemVer gate), `bao-cao-so.vis` (group_by + math), `json-cau-hinh.vis` (fs/JSON), `chuoi-unicode.vis` (Unicode scalar), `tong-hop.vis` (reduce + sort_desc + map.invert), `ten-tieng-viet.vis` (Vietnamese names with diacritics), `ban-ghi-with.vis` (type + with), `enum-match.vis` (enum/match), `ket-qua-result.vis` (Result + ?), `closure-ham-bac-cao.vis` (closure/set), `bat-dong-bo-async.vis` (async/await + spawn), `trait-impl.vis` (trait/impl), `duong-dan.vis` (path), `chuoi-bao-cao.vis` (str), `json-sua.vis` (JSON patch), `csv-tong-hop.vis` (CSV), `url-truy-van.vis` (URL), `thoi-gian.vis` (time), `bytes-bam.vis` (bytes/SHA-256/base64), `thong-ke.vis` (list/map), `mang-echo.vis` (net loopback), `tep-walk.vis` (fs walk/glob), `don-thu-muc.vis` (fs remove_dir/remove_all), `http-get.vis` (http client + mock), `sqlite-giao-dich.vis` (transaction + NULL). Table of contents by task: [`vi-du/README.md`](vi-du/README.md).
- [`docs/VISUP.md`](docs/VISUP.md) — full guide to installation, switching versions, signature verification and offline use with `visup`.
- [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) — comparison measurement results for ViScript (interp/VM) against Python 3 and Rust on 12 micro-benchmarks, including how to reproduce them.
- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md) — public stable contract for `v0.5.0` (released 2026-12-13; SemVer `0.x`).
- [`docs/SPEC.md`](docs/SPEC.md) & [`docs/SPEC-lex.md`](docs/SPEC-lex.md) — full normative specification of the lexical rules, syntax, type system, permissions and CLI.
- [`editors/vscode/README.md`](editors/vscode/README.md) — installation and configuration of the VS Code extension.

---

## Building from source

If you want to build directly from the source repository (requires **Rust `1.100.1`** — pinned by the repo via [`rust-toolchain.toml`](rust-toolchain.toml), install it at [rustup.rs](https://rustup.rs)):

```sh
git clone https://github.com/vifast-oss/ViScript.git
cd ViScript
./vis run vi-du/xin-chao.vis
```

On Windows, run the `sh` commands in this section in **Git Bash** or **WSL** (PowerShell does not
understand `./` sh scripts directly).

Package the release binary (without internal test binaries):

```sh
./bin/vis-release
```

### Repository structure & Contributing

- `crates/` — 24 Rust crates in the main workspace (`0.5.0` released 2026-12-13), 5-layer DAG architecture, 0 `unsafe`.
- `vis-host-wasm/` — independent workspace for the WASI runner (`wasm32-wasip1`).
- `bin/` — development and release toolset (`vis`, `vis-dev`, `vis-release`, `vis-targets`, …).
- `docs/`, `vi-du/`, `test/`, `editors/vscode/` — specifications, examples, test suite and the VS Code extension.

Before submitting a PR, run the mandatory gate `./vis-dev gate --fast` and read [`CONTRIBUTING.md`](CONTRIBUTING.md) together with [`AGENTS.md`](AGENTS.md). The ViScript code blocks in the README use the fence `python title="ViScript"` so that GitHub can temporarily syntax-highlight them (see [`infra/linguist/`](infra/linguist/)) and are automatically checked by `python3 test/readme-examples.py`.

## License

Source code is released under the dual license **MIT OR Apache-2.0**.

The logo, wordmark and brand assets in [`resources/brand/`](resources/brand/) are **not** covered by those two licenses — see [`TRADEMARKS.md`](TRADEMARKS.md).
