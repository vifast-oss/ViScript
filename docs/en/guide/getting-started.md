<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Getting Started with ViScript

[Tiếng Việt](../../vi/guide/getting-started.md) · **English** · [日本語](../../ja/guide/getting-started.md) · [简体中文](../../zh/guide/getting-started.md) · [한국어](../../ko/guide/getting-started.md)

## 1. Purpose and Scope

This document describes the minimal installation procedure, the steps required to compile and run an initial ViScript program, commonly used operational commands, and known constraints that are relevant at the beginning of use. The content applies to the stable `v0.12.0` release and to compatible releases within the `0.11.x` line.

## 2. Prerequisites

- Operating system: Linux, macOS, or Windows (PowerShell).
- A network tool for downloading the installer (`curl` on Linux/macOS; PowerShell on Windows).
- A Rust toolchain is not required to use the prebuilt binary release.
- Write permission to the default `visup` installation directory (`~/.vis/` on Linux/macOS).

## 3. Installation Procedure

The `visup` installer downloads the official release, performs mandatory SHA-256 checksum verification, and places the `vis` command on `PATH` (unless `--no-modify-path` is specified).

### 3.1. Linux and macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

The installer performs the following steps: (i) installs `visup`, (ii) downloads the latest toolchain on the `stable` channel, and (iii) sets that version as the default. After installation, open a new terminal session so that the updated `PATH` is loaded (the installer selects `~/.zshrc`, `~/.bashrc`, or `~/.profile` according to `$SHELL`), or export the environment variable in the current session:

```sh
export PATH="$HOME/.vis/bin:$PATH"
```

Verification:

```sh
vis --version     # vis 0.12.0
visup --version   # visup 0.12.0
```

To update to the latest release, rerun the installation command above (the installer updates both `visup` and the toolchain), or execute:

```sh
visup update stable
visup default stable
```

### 3.2. Windows (PowerShell)

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

Open a new PowerShell session to load the updated `PATH`, then verify with `vis --version`.

Platform note: on Windows, the `crypto.random_bytes`, `crypto.random_token`, and `crypto.uuid_v4` functions use `ring::rand::SystemRandom` (the `windows-csprng` feature). On WASI, or when the corresponding feature is not enabled, the call produces trap `VS0604`. The WASI runtime has not yet been evaluated on Windows.

> **macOS:** the release provides both `arm64` and `x86_64` assets and uses the same installation procedure shown above. The binaries are not officially notarized by Apple; if Gatekeeper blocks a browser-downloaded binary, remove the quarantine attribute with `xattr -d com.apple.quarantine <path-to-vis>`. For offline installation, use `--from-dir` / `-FromDir` with a directory containing the binary appropriate for the target platform.

## 4. Minimal Program

Create a file named `hello.vis`:

```python
let name = "ViScript"
print("Hello, {name}!")
```

Execute it:

```sh
vis run hello.vis
```

Expected output:

```text
Hello, ViScript!
```

### 4.1. Semantic Characteristics Relevant at First Use

- **No implicit `null`:** an absent value is represented by the `T?` type and handled explicitly through `Some`/`None`.
- **Data/behavior model:** data is declared with `type`, and behavior is attached through `impl`; classes and inheritance are not used.
- **Concurrency:** use `spawn`/`await` together with `chan` channels.
- **Unicode identifiers:** variable and function names may use Vietnamese diacritics.
- **Standard library naming:** standard library modules use the `std/*` namespace (for example, `use std/math`).

Task-oriented, runnable lessons are available in the tour: <https://viscript.vifast.org/guide/tour>.

### 4.2. Quick Experiments

- REPL (no file required): `vis repl` (enter `:type <expression>` to inspect a type, `:quit` to exit).
- Browser playground: build with `bin/vis-web-build --apply`, then open `web/dist/` (public deployment: <https://viscript.vifast.org/>).

To run bundled examples from a source checkout (requires cloning the repository):

```sh
vis run web/server/static/content/examples/xin-chao.vis   # Xin chào, ViScript!
vis run web/server/static/content/examples/ham.vis        # Chào Minh, hẹn gặp lại! + 49
```

## 5. Commonly Used Commands

| Command | Function |
|---|---|
| `vis run <file.vis>` | Compile and execute a program. |
| `vis check <file...>` | Perform syntax and static type checking without execution. |
| `vis fmt <file>` | Print canonically formatted source (overwrite with `--write`, verify with `--check`). |
| `vis test` | Run tests in the current directory or project. |
| `vis watch <check\|run\|test> <file...>` | Re-run automatically when files or directories change (`--once` for CI). |
| `vis bundle <file.vis> -o <out.visb>` | Package multiple files into a single `.visb` for distribution. |
| `vis new <directory>` | Scaffold a sample project (`vis.toml`, `src/`, `tests/smoke.vis`). |
| `vis init [--lib\|--bin]` | Initialize `vis.toml` and `.gitignore` in an existing directory. |
| `vis doc <path\|--std>` | Generate documentation from `##` doc comments or inspect `std/<module>` functions (`use std/<module>` + `<module>.<fn>`). |
| `vis explain <VSxxxx>` | Explain a diagnostic code. |
| `vis --help` | Display help (stdout, exit 0). |

## 6. Exit Code Conventions

| Code | Operational meaning |
|---:|---|
| `0` | Successful completion. |
| `1` | A diagnostic was reported (check/compiler), `main` returned `Result.Err`, a test failed, or `fmt --check` detected formatting changes. |
| `2` | Incorrect CLI usage (including syntax/type errors during `run`), or a capability refusal (`VS0604`). |
| `3` | The sandbox kernel cannot be enforced (a capability refusal is reported as `2`/`VS0604`). |
| `4` | `--sandbox-check` cannot read LSM state. |
| `101` | Runtime trap (for example, a failed `assert`, division by zero). |
| `130` | User interruption with Ctrl-C in the REPL. |

Note: when `fn main() -> int` returns `3`, the process still exits with code `0`; the returned integer is not interpreted as a process exit code. Only `Result::Err` returned from `main` yields exit code `1`. To terminate with a specific process exit code, use `proc.exit(code)`.

## 7. Known Limitations (To Be Considered)

- **Strict capability mode (strict-caps):** by default, a program may read, write, or access the network only within the scope declared by `cap`. For quick experiments with arbitrary files, one may temporarily run `vis run --no-strict-caps <file>`; programs that use `use pkg/...` will emit a warning.
- **Statement-level parser recovery:** the parser may report multiple independent errors in a single run; it is advisable to fix errors in the order reported.
- **JSON inside `"..."` strings:** the `{` character starts interpolation and `:` may be interpreted as a format specifier; an expression such as `"{\"a\":1}"` may produce `VS0412`. Prefer a raw string `r"""{"a":1}"""` or brace escaping `"{{\"a\":1}}"`.
- **Floating-point comparison (`float`):** `0.1 + 0.2 == 0.3` evaluates to `false`; compare within a tolerance (for example, `math.abs(a - b) < 1e-6`). `NaN == NaN` also evaluates to `false`.
- **Integer overflow (`int`):** `vis check` may still succeed; at runtime, overflow produces trap `VS0507` (exit `101`). Bounds should be checked before arithmetic.
- **No union type of the form `int | str`:** use an `enum`/`dyn Trait` or separate functions (see [`han-che-ngon-ngu.md`](../../vi/han-che-ngon-ngu.md)).
- **Iteration scope of `for`:** iteration is supported for `list`/`set`/`map`/`str`/`range`/`stream` (and tuples). The form `for i in n` reports `VS0412`; use `for i in 0..n:`.
- **macOS:** see the note in Sections 3.1/3.2.

## 8. Further Reference

- Runnable examples: [`web/server/static/content/examples/`](../../../web/server/static/content/examples/) (task-oriented index: [`README.md`](../../../web/server/static/content/examples/README.md)).
- Standard library overview: [Standard library overview](../stdlib-overview.md).
- CLI reference: [`docs/cli.md`](../cli.md).
- Error handling: [`docs/xu-ly-loi.md`](../../vi/xu-ly-loi.md).
- JSON handling: [`docs/xu-ly-json.md`](../../vi/xu-ly-json.md).
- File and path handling: [`docs/xu-ly-tep.md`](../../vi/xu-ly-tep.md).
- Learning path by level: [`docs/xu-ly-lo-trinh.md`](../../vi/xu-ly-lo-trinh.md).
- End-to-end sample project (CSV-to-JSON CLI): [`docs/xu-ly-du-an-mau.md`](../../vi/xu-ly-du-an-mau.md).
- Common error lookup: [`docs/xu-ly-loi-thuong-gap.md`](../../vi/xu-ly-loi-thuong-gap.md).
- Cheat sheet: [`docs/xu-ly-cheat-sheet.md`](../../vi/xu-ly-cheat-sheet.md).

Additional topical guides (HTTP, SQLite, regex, async, security, migration from Python/JS/Rust, and others) are listed in the documentation index [`docs/README.md`](../README.md).
