<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Standard library overview

[Tiếng Việt](../README.md) · **English** · [日本語](../ja/stdlib-overview.md) · [简体中文](../zh/stdlib-overview.md) · [한국어](../ko/stdlib-overview.md)

As of `main` (public release `v0.12.0`; unreleased `0.13.0` in development): the published `v0.12.0` surface had **461 functions across 29 modules**, while `main` now comprises **486 functions across 33 modules**. Release `v0.7.0` froze the public API at 457 functions/29 modules; `v0.8.0` adds `proc.spawn_with`, `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes` and removes `path.is_abs` (use `path.is_absolute`). The complete signature list is generated into `agent/API-STD.txt` in the repository; the web [reference page](https://viscript.vifast.org/guide/reference) renders the same data with a filter interface.

## New on `main` (0.13.0 in development, not yet released)

- **`std/text`** (4 functions): `text.normalize(s, form)` performs full Unicode normalization (NFC/NFD/NFKC/NFKD; an invalid form returns `Err(Error)`), `text.casefold(s)` is a pragmatic **approximation** of full Unicode CaseFolding (Unicode lowercase plus `ß`/`ẞ` → `ss` and `ς` → `σ`; it does not merge ligatures such as `ﬁ`/`ﬀ` or rare compatibility classes), `text.graphemes(s)` is an **approximate** UAX #29 segmenter (combining marks, variation selectors, emoji modifiers/tags, ZWJ, regional-indicator flag pairs, CRLF; known limits include Hangul jamo, Indic conjunct reordering, exotic keycaps and GB9c, which may split into more clusters than standard UAX #29), and `text.word_count(s)` counts Unicode whitespace-separated words without a morphological dictionary or word-break rules.
- **`std/compress`** (4 functions): `compress.gzip_encode`/`gzip_decode` (RFC 1952; decoding uses `MultiGzDecoder` so concatenated gzip members are accepted) and `compress.zlib_encode`/`zlib_decode` (RFC 1950) operate on `bytes`. Decompression output is capped at **64 MiB** (`COMPRESS_MAX_OUTPUT_BYTES`) to prevent zip bombs; corrupt data or exceeding the cap returns `Err(Error)` rather than panicking.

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
