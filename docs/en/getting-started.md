<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Getting started

[Tiếng Việt](../getting-started.md) · **English** · [日本語](../ja/getting-started.md) · [简体中文](../zh/getting-started.md) · [한국어](../ko/getting-started.md)

## Install with `visup`

Linux / macOS:

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
.\install.ps1
```

`visup` downloads the official release, verifies its SHA-256, installs `vis`
and `visup`, and puts them on your `PATH`. No Rust installation is needed.
Re-running the same one-liner updates both tools.

## Your first program

Create `hello.vis`:

```vis
let name = "ViScript"
print("Hello, {name}!")
```

Run it:

```sh
vis run hello.vis
```

Output: `Hello, ViScript!`

## Everyday commands

```sh
vis check hello.vis   # type-check without running
vis fmt hello.vis     # print formatted source (use --write to save)
vis test              # run tests in the current project
vis new myapp         # scaffold a new project
```

The interactive REPL (v2) accepts multi-line blocks and prints expression
results:

```sh
vis repl
```

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Ran cleanly |
| 1 | `main` returned `Err`, or a check command failed |
| 2 | Syntax/type error before running, wrong command use, or a capability refusal (`VS0604`) |
| 3 | Sandbox kernel cannot be enforced (capability refusal is `2`/`VS0604`) |
| 4 | `--sandbox-check` cannot read LSM state |
| 101 | Runtime trap (`VS05xx`): failed `assert`, division by zero, out-of-range index, budget exceeded |
| 130 | Ctrl-C in the REPL |

Note: `fn main() -> int` returning `3` still exits `0` — the returned integer
is not an exit code. Only `Result::Err` from `main` yields exit code `1`.

## Diagnostics language

Diagnostics default to Vietnamese. Switch with `--lang en` (also
`VIS_LANG=en`, or `[diagnostics] lang = "en"` in `vis.toml`):

```sh
vis run --lang en hello.vis
vis explain VS0412   # explain an error code
```

## Known limits in v0.8.0

- The macOS binary is not yet Apple-notarized; if Gatekeeper blocks a
  browser download, clear quarantine with
  `xattr -d com.apple.quarantine <path-to-vis>`.
- Since `ST-873` (`main`), Windows CSPRNG uses `ring::rand::SystemRandom` (`windows-csprng` feature); WASI without that feature still traps `VS0604`.
- `visup update` follows the configured channel (stable by default).
