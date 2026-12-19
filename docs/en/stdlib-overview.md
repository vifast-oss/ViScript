<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Standard library overview

[Tiếng Việt](../README.md) · **English** · [日本語](../ja/stdlib-overview.md) · [简体中文](../zh/stdlib-overview.md) · [한국어](../ko/stdlib-overview.md)

As of `main` (public release `v0.12.0`; unreleased `0.13.0` in development): the published `v0.12.0` surface had **461 functions across 29 modules**, while `main` now comprises **502 functions across 34 modules**. Release `v0.7.0` froze the public API at 457 functions/29 modules; `v0.8.0` adds `proc.spawn_with`, `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes` and removes `path.is_abs` (use `path.is_absolute`). The complete signature list is generated into `agent/API-STD.txt` in the repository; the web [reference page](https://viscript.vifast.org/guide/reference) renders the same data with a filter interface.

## New on `main` (0.13.0 in development, not yet released)

- **`std/text`** (4 functions): `text.normalize(s, form)` performs full Unicode normalization (NFC/NFD/NFKC/NFKD; an invalid form returns `Err(Error)`), `text.casefold(s)` is a pragmatic **approximation** of full Unicode CaseFolding (Unicode lowercase plus `ß`/`ẞ` → `ss` and `ς` → `σ`; it does not merge ligatures such as `ﬁ`/`ﬀ` or rare compatibility classes), `text.graphemes(s)` is an **approximate** UAX #29 segmenter (combining marks, variation selectors, emoji modifiers/tags, ZWJ, regional-indicator flag pairs, CRLF; known limits include Hangul jamo, Indic conjunct reordering, exotic keycaps and GB9c, which may split into more clusters than standard UAX #29), and `text.word_count(s)` counts Unicode whitespace-separated words without a morphological dictionary or word-break rules.
- **`std/compress`** (4 functions): `compress.gzip_encode`/`gzip_decode` (RFC 1952; decoding uses `MultiGzDecoder` so concatenated gzip members are accepted) and `compress.zlib_encode`/`zlib_decode` (RFC 1950) operate on `bytes`. Decompression output is capped at **64 MiB** (`COMPRESS_MAX_OUTPUT_BYTES`) to prevent zip bombs; corrupt data or exceeding the cap returns `Err(Error)` rather than panicking.
- **`std/coll`** (5 functions): `coll.sorted_insert(xs, item)`, `coll.sorted_remove(xs, item)`, and `coll.merge_sorted(a, b)` return `Result[list[T], Error]` (an unsorted list, `NaN`, incomparable values, or list-size cap ⇒ `Err(Error)`; `merge_sorted` is stable and takes equal elements from `a` first); `coll.rotate_left(xs, n)`/`coll.rotate_right(xs, n)` return `list[T]` (modulo rotation, negative `n` reverses direction, empty ⇒ `[]`, never panics).
- **`std/testing`** (6 functions): `testing.assert_eq`, `assert_ne`, `assert_true`, `assert_false`, `assert_ok`, `assert_err` return `Result[(), Error]` (`Ok(())` on success, data `Err(Error)` on failure — never panic/trap; messages format values compactly with depth/length caps).
- **`std/shell`** (6 pure functions, never runs a shell): `shell.quote_posix`, `quote_windows`, `join_posix`, `join_windows`, `split_posix`, `split_windows` all return `Result[..., Error]`; NUL ⇒ `Err`. POSIX quoting uses the safe set `[A-Za-z0-9_@%+=:,./-]`; Windows quoting follows `CommandLineToArgvW`/MSVCRT (not `cmd.exe` escaping); `split_posix` does no expansion/command substitution and no line-continuation/glob/`~`; `split_windows` splits only on space/tab.
- **`main` additions to existing modules**: `std/time` adds `parse_rfc3339`, `format_rfc3339`, `format_rfc3339_offset`, `add_ms`, `start_of_day`, `now_rfc3339` (mandatory offset `Z`/`±HH:MM` up to ±23:59, fractional seconds truncated to ms, years `0000..=9999`) and IANA/DST `zone_offset`/`format_rfc3339_zone` (below); `std/net` adds `udp_bind`, `udp_local_addr`, `udp_send_to`, `udp_recv_from`, `udp_close`, `resolve` (UDP handles `U<n>`, `max_bytes` 1..=65507, `timeout_ms = 0` blocks, non-UTF-8 ⇒ `Err`; `cap[Net]` applies to bind/send/resolve); `std/crypto` adds `blake3(str) -> str` and `blake3_bytes(list[int]) -> Result[str, Error]` (32-byte hex, pure Rust; no keyed/derive/XOF/SIMD yet); `std/toml` decodes/encodes RFC 3339 offset date-time as a normalized string (local date/time/date-time not yet supported).

- **`std/time` IANA timezone/DST** (2 functions, `ST-1385`): `time.zone_offset(ms, tz) -> Result[int, Error]` returns the offset in **minutes** at UTC instant `ms` (`Asia/Tokyo` 540, `America/New_York` -300 in winter / -240 in summer, `UTC`/`utc` = 0); `time.format_rfc3339_zone(ms, tz) -> Result[str, Error]` prints `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM` (UTC prints `+00:00`, never `Z`, handles date/leap changes and rejects years outside `0000..=9999`). Provider reads TZif v1–v4 from `/usr/share/zoneinfo`, overridden by `VIS_TZDIR` then `TZDIR` (must be absolute), prefers 64-bit blocks, rejects traversal/symlinks/files >1 MiB, caches up to 32 entries per thread; missing tzdb/Windows/WASI ⇒ `Err`, `UTC`/`utc` always works; `--interp`≡VM. Basic POSIX-TZ footer only (unsupported footers fall back to the last transition/type 0; pre-first-transition uses type 0; odd LMT seconds truncate to minutes). **No first-class `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime` types yet**, and `std/toml` local date/time remains unsupported.
- **Lazy `stream[T]` adapters** (`ST-1386`, total **20** methods): lazy `flat_map(fn(T) -> list[U])`, `take_while(fn(T) -> bool)`, `drop_while(fn(T) -> bool)`, `enumerate()` (pair `tuple[int, T]` like `list.enumerate`), `chain(stream|list)`, `zip(stream|list)`; consumers `fold(init, fn(acc, x))`, `any(fn)`, `all(fn)`, `find(fn) -> T?`, `last() -> T?`, `nth(int) -> T?`. Tyck checks callbacks/arity/types (`VS0412`/`VS0401`), interp≡VM, GC handles new ops, `Value` stays 32 B. Limits: `flat_map` callback only returns `list[U]` (not a stream); no `Iterator[T]` trait/`Iterable`/`.lazy()`/`for await`/`stream[Result[T,E]]`/`try_*`; `zip` may pull one extra element from the longer side when the shorter side ends.
- **Derives `Default`/`Ord`/`Hash`** (`ST-1388`): concrete and generic `type`/`enum` accept `derives Default, Ord, Hash`; `T.default()`/`T.default[int]()` builds a default (primitives 0/false/""/…, empty containers, `None`, `Result` prefers `Ok(default T)`, records all fields, enum picks the first constructible variant; no `#[default]`; nested generic field instantiation not deeply analysed); `Ord` generates `cmp(self, other) -> int` (-1/0/1 lexicographic by field/variant declaration order, nested list/set/map/Option/Result/record/enum); `Hash` generates `hash(self) -> int` FNV-1a 64-bit returning a non-negative 63-bit int, sets/maps order-independent; universal `x.cmp(y)`/`x.hash()` and bounds `[T: Ord]`/`[T: Hash]`; user `impl` wins. `float`/`fn`/unsupported types are rejected `VS0403` for `Ord`/`Hash` (`t0628`/`t0629`), `Default` uses `t0630`/`t0631` (`t0627` is `cap[Env] @`, not a derive message); unknown derives still rejected.
- **Profiler subset** (`ST-1390`): `vis run --profile <file>` / `--profile=<file>` writes a one-line JSON report (`schema_version`, `engine`, `steps`, `elapsed_us`, `exit_code`, `stdout_bytes`, `stderr_bytes`, `functions[{name,calls}]` sorted by byte name; lambdas `<lambda>`, module/`$async` prefixes stripped); not allowed with `--dry`/`--dump-bytecode`/`--dump-deps`; errors before runtime write nothing; no effect on program stdout/stderr/exit; limitations: `--workers > 1` may omit worker calls from `functions`, special async entries may omit `main`, debugger DAP/coverage lcov not included.
- **Capability enforcement and plugin ABI on `main`**: `cap[Env]` and `cap[Term]` are enforced under strict caps (`--strict-caps` default, or whenever the program declares any cap): `env.get`/`has`/`get_or`/`require` require a matching `cap[Env]` (`@ "NAME"` allowlist or bare/`@ "*"` for all variables), `env.vars` returns only allowed entries, `std/term.*` and `io.is_tty`/`io.read_line`/`io.read_stdin` require `cap[Term]`; missing capability traps `VS0604` naming only the variable. `env.parse`, `io.eprint`/`eprintln`, `print`/stdout, and `std/log` do not require `cap[Term]`. Plugin ABI is now `VIS_PLUGIN_ABI_V3 = 3` (compatible with V1/V2; manifest v3 `timeout_ms`/`memory_max`/`fuel`; `fuel` is parsed but not runtime-enforced yet, `memory_max` is static-only, bytes streaming is not implemented, and WASI still grants only `cap[Dir]`).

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
