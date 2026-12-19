<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Standard library overview

[Tiếng Việt](../README.md) · **English** · [日本語](../ja/stdlib-overview.md) · [简体中文](../zh/stdlib-overview.md) · [한국어](../ko/stdlib-overview.md)

As of `main` (`v0.12.0`), `v0.12.0` keeps the same surface (architecture/error-model/docs changes only): the standard library API comprises **469 functions across 31 modules** (including `std/text` — Unicode normalization/casefold/graphemes/word count — and `std/compress` — gzip/zlib with a 64 MiB decompression cap). Release `v0.7.0` froze the public API at 457 functions/29 modules; `v0.8.0` adds `proc.spawn_with`, `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes` and removes `path.is_abs` (use `path.is_absolute`). The complete signature list is generated into `agent/API-STD.txt` in the repository; the web [reference page](https://viscript.vifast.org/guide/reference) renders the same data with a filter interface.

Modules are grouped under the `std/...` namespace: arguments, collections, strings,
numbers, time, IO, filesystem, network, processes, SQLite, JSON/TOML,
regex, crypto helpers, and more. Functions that can fail return
`Result[T, Error]`.

## Intrinsic methods

`Option` and `Result` share a 23-method core — `map`, `and_then`,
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
