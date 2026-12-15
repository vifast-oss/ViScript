<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Standard library overview

[Tiếng Việt](../thu-vien-chuan.md) · **English** · [日本語](../ja/stdlib-overview.md) · [简体中文](../zh/stdlib-overview.md) · [한국어](../ko/stdlib-overview.md)

On `main` after ST-950b + ST-975/VD-922 the API is **462 functions in 29 modules**. Release `v0.7.0` froze the public standard-library API at **457 functions in
29 modules** (`std/bit` and `std/term` added; `fs.read_raw`/`fs.write_raw`, `proc.run_out`/`run_with_out` + `ProcOut`, streaming I/O, Windows CSPRNG included; the `v0.6.0` release had 420 functions in 27 modules). The full signature list is generated into `agent/API-STD.txt`
in the repository, and the web [reference page](https://viscript.vifast.org/en/guide/reference)
renders it with a filter box.

Modules group the `std.*` namespace: arguments, collections, strings,
numbers, time, IO, filesystem, network, processes, SQLite, JSON/TOML,
regex, crypto helpers, and more. Functions that can fail return
`Result[T, Error]`.

## Intrinsic methods

`Option` and `Result` share a 20-method core — `map`, `and_then`,
`unwrap_or`, `ok_or`, `context`, … — so absence and failure compose without
`null` or exceptions. Lists, strings, maps, sets, streams, and bytes carry
their own intrinsic methods:

```vis
let xs = [1, 2, 3, 4]
print(xs.map(x => x * x).filter(x => x > 5).sum())
print("  hello  ".trim().upper())
```

```vis
let name: str? = Some("An")
print(name.unwrap_or("friend"))
```

## Reading input

```vis
use std/io

io.eprint("Your name? ")
let name = match io.read_line():
    Ok(s): s.trim()
    Err(e): "friend"
print("Hello, {name}!")
```

On the web, type the input into the playground's input box instead; each
line answers one `io.read_line()` call.
