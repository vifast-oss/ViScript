<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Standard library overview

[Tiếng Việt](../README.md) · **English** · [日本語](../ja/stdlib-overview.md) · [简体中文](../zh/stdlib-overview.md) · [한국어](../ko/stdlib-overview.md)

As of `main` (`v0.14.0`, released 2026-12-19; `main` after `ST-1401`/`ST-1418`/`ST-1433` adds `std/sync`: **594 functions across 35 modules**; historical `v0.13.0`: 502 functions across 34 modules; `v0.12.0`: 461 functions across 29 modules): the current `main` surface comprises **594 functions across 35 modules**. Release `v0.7.0` froze the public API at 457 functions/29 modules; `v0.8.0` adds `proc.spawn_with`, `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes` and removes `path.is_abs` (use `path.is_absolute`). The complete signature list is generated into `agent/API-STD.txt` in the repository; the web [reference page](https://viscript.vifast.org/guide/reference) renders the same data with a filter interface.

## New in `v0.14.0` (released 2026-12-19)

`v0.14.0` is an **additive** release (`ST-1393`, `VD-1010`/`VD-1011`) focused on first-class time types, IANA/DST timezones and TOML local date-time. No existing API was removed or changed (`API-STD` grows from 502 to **565 functions across 34 modules**; `565 = 248 Result + 64 Option + 253 non-channel`; `API-CODES` remains 59).

- **Seven first-class built-in types** (`Value::Time(Rc<TimeValue>)`, `Value` stays 32 B): `Instant` (UTC epoch milliseconds), `DateTime` (instant + fixed offset ±23:59), `TimeZone` (`Utc` / fixed offset / IANA name), `ZonedDateTime` (instant + `TimeZone` + current offset), `PlainDate`, `PlainTime`, `PlainDateTime` (civil date/time without timezone). Millisecond precision, proleptic Gregorian years `0000..=9999`, `==`/`!=`, `cmp`/`hash`, `show`/`str` (canonical formats), `SendValue::Time` for workers; wrong type assignment is rejected statically with `VS0412`. `PlainDateTime.epoch_ms()`/`from_ms()` treat civil time as if UTC; `DateTime` does not retain the `-00:00` sign.
- **63 new `std/time` functions** (22 → 85): `Instant` 6 (`instant_now`/`from_ms`/`ms`/`add_ms`/`diff_ms`/`format_utc`), `DateTime` 10 (`datetime_now`/`from_ms`/`parse`/`format`/`instant`/`ms`/`offset`/`plain`/`add_ms`/`weekday`), `TimeZone` 6 (`zone`/`zone_utc`/`zone_fixed`/`zone_name`/`zone_is_fixed`/`zone_offset_at`), `ZonedDateTime` 13 (`in_zone`/`zoned_from_ms`/`zoned_from_plain`/`zoned_instant`/`zoned_ms`/`zoned_zone`/`zoned_offset`/`zoned_format`/`zoned_plain`/`zoned_datetime`/`zoned_with_zone`/`zoned_add_ms`/`zoned_start_of_day`), `PlainDate` 9, `PlainTime` 8, `PlainDateTime` 11. Short method aliases via `time_method_alias` (`d.format()`, `i.epoch_ms()`, `zdt.format()`, `pd.add_days(1)`, `p.in_zone(z, "reject")`, …) match between type checker and runtime; full `time.*` calls remain available.
- **Explicit DST gap/fold policy**: `zoned_from_plain(pdt, zone, policy)` (and `pdt.in_zone(zone, policy)`) takes `reject|earlier|later|compatible`. For a **gap** (spring-forward nonexistent local time): `reject` ⇒ `Err`, `earlier` = earliest instant, `later`/`compatible` = latest instant. For a **fold** (fall-back repeated local time): `reject` ⇒ `Err`, `earlier`/`compatible` = earliest instant, `later` = latest instant. `zoned_start_of_day` uses `compatible`.
- **IANA tzdb provider**: prefers `/usr/share/zoneinfo`, overridden by `VIS_TZDIR` then `TZDIR` (absolute paths), TZif v1–v4 validation, per-thread cache 32. On native targets, an **embedded fallback of 33 common IANA zones** is used when the system provider fails/is missing (Windows/minimal hosts). WASM does not bundle the table (keeps the 1.90 MiB gzip budget, warning above 1.80 MiB; `ST-1403` is 1,335,798 B): use UTC, fixed offsets or `VIS_TZDIR`; missing tzdb ⇒ `Err`.
- **TOML local date/time/local date-time**: `std/toml` decodes/encodes local date-time (`1979-05-27T07:32:00`, space normalized to `T`), local date (`1979-05-27`) and local time (`07:32:00`) as canonical strings in `Json.Str`, preserving up to 9 fractional digits; valid date/time strings encode unquoted.

**Honest limits of `v0.14.0`**: not the full Temporal API (7 types only, milliseconds, years `0000..=9999`, Gregorian only, no custom format strings for the new types); `PlainDateTime.epoch_ms()`/`from_ms()` are civil-time-as-UTC; `DateTime` does not keep `-00:00`; TZif parser remains a subset (basic POSIX-TZ footer); embedded fallback covers 33 zones on native only; WASM without tzdb returns `Err`; `sleep_ms` stays synchronous. Wider hardening/concurrency/HTTP/plugin-runtime items in `KE-HOACH-0.14.0.md` are **not** part of this release; soak 24h/fuzz 8h were not run on this release; no `1.0.0` tag. See [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md).

- **Current `main` addition (`ST-1418`, 0.15-2B)**: `std/sync` adds 14 functions — `AtomicInt`/`AtomicBool` (`new/load/store/add/sub/swap/cas`, `Ordering::SeqCst`; `store` returns previous value) and closure-scoped `Mutex`/`RwLock`/`Once`/`WaitGroup`/`Semaphore` (`mutex_new`/`mutex_with`, `rwlock_new`/`rwlock_read`/`rwlock_write`, `once_new`/`once_with`, `waitgroup_new`/`waitgroup_add`/`waitgroup_done`/`waitgroup_wait`, `semaphore_new`/`semaphore_available`/`semaphore_with`; RAII unlock on trap, non-poisoning, same-thread reentry returns `Err`, callback `Pending` traps; `once_with` error resets for retry; semaphore permit RAII with finite timeout; `ST-1429` adds keyed BLAKE3 `crypto.blake3_keyed`/`blake3_keyed_bytes` with 32-byte key). `main`: **594 functions / 35 modules** (`594 = 259 Result + 64 Option + 271 non-channel`); `ST-1433` adds `http.sse(stream[str]) -> HttpResp` (chunked `text/event-stream`, lazy per-event writes, `HEAD` does not pull). Limits: no `Mutex[T]`/`try_with`.

## Historical: new in `v0.13.0` (released 2026-12-19)

- **`std/text`** (4 functions): `text.normalize(s, form)` performs full Unicode normalization (NFC/NFD/NFKC/NFKD; an invalid form returns `Err(Error)`), `text.casefold(s)` is a pragmatic **approximation** of full Unicode CaseFolding (Unicode lowercase plus `ß`/`ẞ` → `ss` and `ς` → `σ`; it does not merge ligatures such as `ﬁ`/`ﬀ` or rare compatibility classes), `text.graphemes(s)` is an **approximate** UAX #29 segmenter (combining marks, variation selectors, emoji modifiers/tags, ZWJ, regional-indicator flag pairs, CRLF; known limits include Hangul jamo, Indic conjunct reordering, exotic keycaps and GB9c, which may split into more clusters than standard UAX #29), and `text.word_count(s)` counts Unicode whitespace-separated words without a morphological dictionary or word-break rules.
- **`std/compress`** (4 functions): `compress.gzip_encode`/`gzip_decode` (RFC 1952; decoding uses `MultiGzDecoder` so concatenated gzip members are accepted) and `compress.zlib_encode`/`zlib_decode` (RFC 1950) operate on `bytes`. Decompression output is capped at **64 MiB** (`COMPRESS_MAX_OUTPUT_BYTES`) to prevent zip bombs; corrupt data or exceeding the cap returns `Err(Error)` rather than panicking.
- **`std/coll`** (5 functions): `coll.sorted_insert(xs, item)`, `coll.sorted_remove(xs, item)`, and `coll.merge_sorted(a, b)` return `Result[list[T], Error]` (an unsorted list, `NaN`, incomparable values, or list-size cap ⇒ `Err(Error)`; `merge_sorted` is stable and takes equal elements from `a` first); `coll.rotate_left(xs, n)`/`coll.rotate_right(xs, n)` return `list[T]` (modulo rotation, negative `n` reverses direction, empty ⇒ `[]`, never panics).
- **`std/testing`** (6 functions): `testing.assert_eq`, `assert_ne`, `assert_true`, `assert_false`, `assert_ok`, `assert_err` return `Result[(), Error]` (`Ok(())` on success, data `Err(Error)` on failure — never panic/trap; messages format values compactly with depth/length caps).
- **`std/shell`** (6 pure functions, never runs a shell): `shell.quote_posix`, `quote_windows`, `join_posix`, `join_windows`, `split_posix`, `split_windows` all return `Result[..., Error]`; NUL ⇒ `Err`. POSIX quoting uses the safe set `[A-Za-z0-9_@%+=:,./-]`; Windows quoting follows `CommandLineToArgvW`/MSVCRT (not `cmd.exe` escaping); `split_posix` does no expansion/command substitution and no line-continuation/glob/`~`; `split_windows` splits only on space/tab.
- **Historical `v0.13.0` additions to existing modules**: `std/time` adds `parse_rfc3339`, `format_rfc3339`, `format_rfc3339_offset`, `add_ms`, `start_of_day`, `now_rfc3339` (mandatory offset `Z`/`±HH:MM` up to ±23:59, fractional seconds truncated to ms, years `0000..=9999`) and IANA/DST `zone_offset`/`format_rfc3339_zone` (below); `std/net` adds `udp_bind`, `udp_local_addr`, `udp_send_to`, `udp_recv_from`, `udp_close`, `resolve` (UDP handles `U<n>`, `max_bytes` 1..=65507, `timeout_ms = 0` blocks, non-UTF-8 ⇒ `Err`; `cap[Net]` applies to bind/send/resolve); `std/crypto` adds `blake3(str) -> str` and `blake3_bytes(list[int]) -> Result[str, Error]` (32-byte hex, pure Rust; no keyed/derive/XOF/SIMD yet); `std/toml` decodes/encodes RFC 3339 offset date-time as a normalized string (local date/time/date-time not yet supported).

- **`std/time` IANA timezone/DST** (2 functions, `ST-1385`): `time.zone_offset(ms, tz) -> Result[int, Error]` returns the offset in **minutes** at UTC instant `ms` (`Asia/Tokyo` 540, `America/New_York` -300 in winter / -240 in summer, `UTC`/`utc` = 0); `time.format_rfc3339_zone(ms, tz) -> Result[str, Error]` prints `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM` (UTC prints `+00:00`, never `Z`, handles date/leap changes and rejects years outside `0000..=9999`). Provider reads TZif v1–v4 from `/usr/share/zoneinfo`, overridden by `VIS_TZDIR` then `TZDIR` (must be absolute), prefers 64-bit blocks, rejects traversal/symlinks/files >1 MiB, caches up to 32 entries per thread; missing tzdb/Windows/WASI ⇒ `Err`, `UTC`/`utc` always works; `--interp`≡VM. Basic POSIX-TZ footer only (unsupported footers fall back to the last transition/type 0; pre-first-transition uses type 0; odd LMT seconds truncate to minutes). At the time of `v0.13.0` there were no first-class `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime` types yet and `std/toml` local date/time was unsupported; these were added in `v0.14.0` (historical note).
- **Lazy `stream[T]` adapters** (`ST-1386`, `ST-1415`, total **22** methods): lazy `flat_map(fn(T) -> list[U] | stream[U])` (nested streams flattened lazily, `ST-1423`), `take_while(fn(T) -> bool)`, `drop_while(fn(T) -> bool)`, `enumerate()` (pair `tuple[int, T]` like `list.enumerate`), `chain(stream|list)`, `zip(stream|list)`; consumers `fold(init, fn(acc, x))`, `any(fn)`, `all(fn)`, `find(fn) -> T?`, `last() -> T?`, `nth(int) -> T?`, `try_collect() -> Result[list[T], E]`, `try_for_each(fn(T) -> ()) -> Result[(), E]` (on `stream[Result[T,E]]`, short-circuiting at `Err` without pulling further). Tyck checks callbacks/arity/types (`VS0412`/`VS0401`), interp≡VM, GC handles new ops, `Value` stays 32 B. Limits: no `Iterator[T]` trait/`Iterable`/`.lazy()`/`for await`; `try_*` catches element `Err` only (source errors still trap); since `ST-1409`, `zip` estimates remaining length for List/Set/Range pipelines and pulls the shorter side first, avoiding extra pulls from the longer side when estimable (otherwise one extra element may still be pulled).
- **Derives `Default`/`Ord`/`Hash`** (`ST-1388`): concrete and generic `type`/`enum` accept `derives Default, Ord, Hash`; `T.default()`/`T.default[int]()` builds a default (primitives 0/false/""/…, empty containers, `None`, `Result` prefers `Ok(default T)`, records all fields, enum picks the first constructible variant; no `#[default]`; nested generic field instantiation not deeply analysed); `Ord` generates `cmp(self, other) -> int` (-1/0/1 lexicographic by field/variant declaration order, nested list/set/map/Option/Result/record/enum); `Hash` generates `hash(self) -> int` FNV-1a 64-bit returning a non-negative 63-bit int, sets/maps order-independent; universal `x.cmp(y)`/`x.hash()` and bounds `[T: Ord]`/`[T: Hash]`; user `impl` wins. `float`/`fn`/unsupported types are rejected `VS0403` for `Ord`/`Hash` (`t0628`/`t0629`), `Default` uses `t0630`/`t0631` (`t0627` is `cap[Env] @`, not a derive message); unknown derives still rejected.
- **Profiler subset** (`ST-1390`): `vis run --profile <file>` / `--profile=<file>` writes a one-line JSON report (`schema_version`, `engine`, `steps`, `elapsed_us`, `exit_code`, `stdout_bytes`, `stderr_bytes`, `functions[{name,calls}]` sorted by byte name; lambdas `<lambda>`, module/`$async` prefixes stripped); not allowed with `--dry`/`--dump-bytecode`/`--dump-deps`; errors before runtime write nothing; no effect on program stdout/stderr/exit; since `ST-1398`: aggregates worker calls (`--workers > 1`) and async entries (`async fn main`); debugger DAP/coverage lcov not included.
- **Historical: capability enforcement and plugin ABI in `v0.13.0`**: `cap[Env]` and `cap[Term]` are enforced under strict caps (`--strict-caps` default, or whenever the program declares any cap): `env.get`/`has`/`get_or`/`require` require a matching `cap[Env]` (`@ "NAME"` allowlist or bare/`@ "*"` for all variables), `env.vars` returns only allowed entries, `std/term.*` and `io.is_tty`/`io.read_line`/`io.read_stdin` require `cap[Term]`; missing capability traps `VS0604` naming only the variable. `env.parse`, `io.eprint`/`eprintln`, `print`/stdout, and `std/log` do not require `cap[Term]`. Plugin ABI is now `VIS_PLUGIN_ABI_V3 = 3` (compatible with V1/V2; manifest v3 `timeout_ms`/`memory_max`/`fuel`; `fuel` is parsed but not runtime-enforced yet, `memory_max` is static-only, bytes streaming is not implemented, and WASI still grants only `cap[Dir]`).

Modules are grouped under the `std/...` namespace: arguments, collections, strings,
numbers, time, IO, filesystem, network, processes, SQLite, JSON/TOML,
regex, crypto helpers, and more. Functions that can fail return
`Result[T, Error]`. Since `ST-1417`, the built-in `Error` record also carries machine-readable
`kind: str` and `code: str` fields (defaults `"error"` and `""`; the old 3-field syntax still works),
and `Result.context` preserves the source error's `kind`/`code`.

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
