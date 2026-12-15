<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# CLI reference

[Tiếng Việt](../cli.md) · **English** · [日本語](../ja/cli.md) · [简体中文](../zh/cli.md) · [한국어](../ko/cli.md)

| Command | Purpose |
|---|---|
| `vis run <file.vis>` | Run a program on the VM (default; use `--interp` for the HIR interpreter) |
| `vis run -e "<code>"` | Run a one-line program |
| `vis check <file.vis>` | Type-check without running; prints `VSxxxx` codes |
| `vis test` | Run project tests |
| `vis fmt <file.vis>` | Format in place (`--check` verifies only) |
| `vis repl` | Interactive REPL v2 (multi-line blocks, expression results) |
| `vis doc` | Render project documentation |
| `vis explain VS0412` | Explain an error code |
| `vis new <name>` | Scaffold a new project |
| `vis pkg ...` | Package management |
| `vis bundle ...` | Produce a distributable bundle |
| `vis lsp` | Language server (used by the VS Code extension) |
| `vis watch ...` | Re-run on file changes |

## Diagnostic language

Three equivalent ways, highest priority first:

1. `--lang vi|en|ja|zh|ko` on the command line
2. `VIS_LANG` environment variable
3. `[diagnostics] lang = "en"` in `vis.toml`

Invalid or missing values fall back to Vietnamese (`vi`).

## Capabilities

Programs declare the ambient capabilities they need (for example file or
network access) in their capability header. Native runs enforce them with
`--strict-caps` by default; denied operations fail with `VS0604` and exit
code 2. `--grant` widens a specific capability for a single run. The web
playground grants no filesystem, network, process, or SQLite capability at
all — that boundary lives in the browser host, so there is no flag to lift
it there.

## Exit codes

`0` clean · `1` `Err` from `main` or failed check command · `2`
syntax/type/permission errors · `101` runtime traps (`VS05xx`).
