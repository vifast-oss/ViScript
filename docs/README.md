<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript documentation

**English (primary)** · [Tiếng Việt](vi/README.md) · [日本語](ja/README.md) · [简体中文](zh/README.md) · [한국어](ko/README.md)

> **Language policy (0.11.0)**: English is the primary public documentation language. The English core set lives at the root of `docs/`; maintained translations live in `docs/vi/`, `docs/ja/`, `docs/zh/`, and `docs/ko/`. The Vietnamese long-form guides remain available under their existing file names as legacy references until translated.

- Current documented release: `v0.11.0` (2026-12-18).

## 1. Scope

This directory is the canonical index of ViScript documentation. Links are grouped by purpose: getting started, language reference, standard library and task guides, end-to-end tutorials, migration guides, and operational/technical notes. When documents conflict, follow the order: code + tests → `SPEC-lex.md`/`SPEC.md` → `agent/DECISIONS.md` and the compatibility contract → guides.

## 2. Getting started and quick reference

| Document | Contents |
|---|---|
| [`getting-started.md`](getting-started.md) | Installation, first program, CLI conventions and known limitations. |
| [`cli.md`](cli.md) | CLI manual: commands, flags, exit codes, CI recipes. |
| [`tour.md`](tour.md) | Guided language tour with runnable snippets. |
| [`stdlib-overview.md`](stdlib-overview.md) | Standard library module map (`461` functions / `29` modules). |
| [`faq.md`](faq.md) | Frequently asked questions (`size`/`kib`, `float`, `//`/`%`, indexing, `check` vs traps, `main -> Result`, multilingual diagnostics). |
| [`xu-ly-cheat-sheet.md`](xu-ly-cheat-sheet.md) | Quick syntax and runnable-snippet reference. |
| [`xu-ly-lo-trinh.md`](xu-ly-lo-trinh.md) | Five-level learning path with exercises and self-check criteria. |

## 3. Specification, compatibility and design

| Document | Contents |
|---|---|
| [`SPEC-lex.md`](SPEC-lex.md) | Lexical specification: tokens, literals, escapes, interpolation, `VS01xx` codes. |
| [`SPEC.md`](SPEC.md) | Normative language specification: syntax, types, capabilities, CLI, plugin ABI, platforms. |
| [`COMPATIBILITY.md`](COMPATIBILITY.md) | Public stability and compatibility contract for `v0.11.0` (SemVer `0.x`). |
| [`nang-cap-0.10-len-0.11.md`](nang-cap-0.10-len-0.11.md) | Upgrade guide from 0.11.x to 0.11.0 (English-first docs/web, redundant component cleanup; no API break). |
| [`nang-cap-0.9-len-0.10.md`](nang-cap-0.9-len-0.10.md) | Upgrade guide 0.9.x → 0.11.0 (historical). |
| [`nang-cap-0.8-len-0.9.md`](nang-cap-0.8-len-0.9.md) | Upgrade guide 0.8.x → 0.9.0 (historical). |
| [`nang-cap-0.7-len-0.8.md`](nang-cap-0.7-len-0.8.md) | Upgrade guide 0.7.x → 0.8.0 (historical). |
| [`VISUP.md`](VISUP.md) | `visup` guide: installation, channels/toolchains, verification, updates. |
| [`ViScript-thiet-ke.md`](ViScript-thiet-ke.md) | Language design document (historical/reference). |
| [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md) | Multilingual diagnostics: `explain`/diagnostic scope and localization conventions. |
| [`han-che-ngon-ngu.md`](han-che-ngon-ngu.md) | Current language limitations and workarounds. |
| [`phuong-thuc-loi.md`](phuong-thuc-loi.md) | Core methods of list/str/map/set/stream/chan/Span/Error. |
| [`adr/`](adr/) | Architecture decision records (ADRs). |

## 4. Standard library and task guides

| Document | Contents |
|---|---|
| [`thu-vien-chuan.md`](thu-vien-chuan.md) | Standard library overview: 29 modules (461 functions, `v0.11.0`) grouped by task. |
| [`xu-ly-json.md`](xu-ly-json.md) | JSON: decode/encode, dot-path, JSON Pointer, merge patch, NDJSON. |
| [`xu-ly-csv.md`](xu-ly-csv.md) | CSV: parse/encode, header/record, column selection, aggregation, schema writes. |
| [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md) | UTC time: parse/format, duration, monotonic time. |
| [`xu-ly-chuoi.md`](xu-ly-chuoi.md) | Unicode strings: scalar/byte operations, slicing, search/replace, parsing, formatting. |
| [`xu-ly-loi.md`](xu-ly-loi.md) | Error handling: `Option`/`Result`, `?`, `??`/`?.`, traps and `Err`. |
| [`xu-ly-tep.md`](xu-ly-tep.md) | Files/paths: `path.*`, text/binary I/O, JSON/bytes, filesystem operations, `cap`. |
| [`xu-ly-http.md`](xu-ly-http.md) | HTTP client/server: requests/responses, timeouts, capability access. |
| [`xu-ly-sqlite.md`](xu-ly-sqlite.md) | SQLite: parameterized queries, transactions, RowSet/SqlValue. |
| [`xu-ly-regex.md`](xu-ly-regex.md) | Regex: find/groups/replace/split, inline flags, limits. |
| [`xu-ly-rand-va-bam.md`](xu-ly-rand-va-bam.md) | Randomness and hashing/crypto: PRNG/CSPRNG, SHA/HMAC, base64. |
| [`xu-ly-cli-va-moi-truong.md`](xu-ly-cli-va-moi-truong.md) | CLI/environment: `argv`, `args`, `env`, `io`, `proc`. |
| [`xu-ly-so-va-tien.md`](xu-ly-so-va-tien.md) | Numbers and money: `int/float/size/percent`, rounding, parsing. |
| [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md) | `list`: transforms, filters, sorting, grouping, COW. |
| [`xu-ly-map-va-set.md`](xu-ly-map-va-set.md) | `map`/`set`: operations, insertion order, set algebra. |
| [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md) | Data types, `match`, `Option`/`Result`, `derives`. |
| [`xu-ly-ham.md`](xu-ly-ham.md) | Functions/closures, default/named/variadic parameters, HOF, pipe. |
| [`xu-ly-vong-lap.md`](xu-ly-vong-lap.md) | Loops (`for/while/loop`), `break/continue`, snapshots. |
| [`xu-ly-generic.md`](xu-ly-generic.md) | Generics: generic functions/types, bounds and conventions. |
| [`xu-ly-trait.md`](xu-ly-trait.md) | Traits, `impl`, `dyn Trait`. |
| [`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md) | Async: `async/await`, `spawn`, channels, streams. |
| [`xu-ly-cau-hinh.md`](xu-ly-cau-hinh.md) | Configuration: TOML/INI/dotenv, merging and source precedence. |
| [`xu-ly-url-va-tcp.md`](xu-ly-url-va-tcp.md) | URL/query and TCP (loopback/client/server with capabilities). |
| [`xu-ly-unicode.md`](xu-ly-unicode.md) | Unicode and Vietnamese: bytes/scalars/graphemes, normalization. |
| [`xu-ly-bytes-va-ma-hoa.md`](xu-ly-bytes-va-ma-hoa.md) | Bytes and encodings: hex/base64/bytes/endianness. |
| [`xu-ly-bao-mat.md`](xu-ly-bao-mat.md) | Application security: `cap`, paths, SQL, secrets, TLS. |
| [`xu-ly-du-lieu-lon.md`](xu-ly-du-lieu-lon.md) | Large data: lines/chunks/streaming/transactions. |
| [`xu-ly-du-an.md`](xu-ly-du-an.md) | Project layout: modules, tests, `vis.toml`, packages. |
| [`xu-ly-du-an-mau.md`](xu-ly-du-an-mau.md) | End-to-end sample project (CSV → JSON CLI). |
| [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md) | Testing: `test fn`, fixtures, CI. |
| [`xu-ly-hieu-nang.md`](xu-ly-hieu-nang.md) | Performance: cost traps, measurement, careful optimization. |
| [`xu-ly-cong-thuc.md`](xu-ly-cong-thuc.md) | Cookbook of short recipes by task. |

## 5. End-to-end tutorials

| Document | Contents |
|---|---|
| [`huong-dan-cli-todo.md`](huong-dan-cli-todo.md) | Task manager CLI (JSON, `proc.exit`, shell tests). |
| [`huong-dan-etl.md`](huong-dan-etl.md) | ETL CSV → JSON. |
| [`huong-dan-csv-sqlite.md`](huong-dan-csv-sqlite.md) | CSV import into SQLite (upsert, transaction). |
| [`huong-dan-sqlite-migration.md`](huong-dan-sqlite-migration.md) | Versioned SQLite migrations. |
| [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md) | JSON API + SQLite CRUD. |
| [`huong-dan-api-validate.md`](huong-dan-api-validate.md) | Request JSON validation for APIs. |
| [`huong-dan-http-router.md`](huong-dan-http-router.md) | Multi-route HTTP router/middleware. |
| [`huong-dan-http-cache.md`](huong-dan-http-cache.md) | HTTP cache (`ETag`, `304`). |
| [`huong-dan-webhook.md`](huong-dan-webhook.md) | End-to-end JSON webhook. |
| [`huong-dan-webhook-hmac.md`](huong-dan-webhook-hmac.md) | HMAC-SHA256 webhook authentication. |
| [`huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md) | Idempotent webhooks with SQLite. |
| [`huong-dan-log-cau-truc.md`](huong-dan-log-cau-truc.md) | Structured logging (JSON/text, context fields). |
| [`huong-dan-chay-dinh-ky.md`](huong-dan-chay-dinh-ky.md) | Safe periodic jobs. |
| [`huong-dan-phan-trang-api.md`](huong-dan-phan-trang-api.md) | Paginated API calls (cursor/next). |

## 6. Coming from other languages

| Document | Contents |
|---|---|
| [`xu-ly-tu-python.md`](xu-ly-tu-python.md) | Python → ViScript. |
| [`xu-ly-tu-javascript.md`](xu-ly-tu-javascript.md) | JavaScript/TypeScript → ViScript. |
| [`xu-ly-tu-rust.md`](xu-ly-tu-rust.md) | Rust → ViScript. |
| [`xu-ly-tu-java.md`](xu-ly-tu-java.md) | Java → ViScript. |
| [`xu-ly-tu-go.md`](xu-ly-tu-go.md) | Go → ViScript. |
| [`xu-ly-tu-c.md`](xu-ly-tu-c.md) | C/C++ → ViScript. |
| [`xu-ly-tu-kotlin.md`](xu-ly-tu-kotlin.md) | Kotlin → ViScript. |
| [`xu-ly-tu-csharp.md`](xu-ly-tu-csharp.md) | C# → ViScript. |
| [`xu-ly-tu-swift.md`](xu-ly-tu-swift.md) | Swift → ViScript. |

## 7. Debugging, benchmarks and operations

| Document | Contents |
|---|---|
| [`xu-ly-loi-thuong-gap.md`](xu-ly-loi-thuong-gap.md) | Error lookup by `VSxxxx` code and resolution. |
| [`go-loi-viscript.md`](go-loi-viscript.md) | Systematic debugging workflow. |
| [`BENCHMARKS.md`](BENCHMARKS.md) | Benchmark results (read the measurement conditions). |
| [`phat-hanh-v0.5.0.md`](phat-hanh-v0.5.0.md) | Historical v0.5.0 release runbook (process reference). |
| [`hoc-tap/README.md`](hoc-tap/README.md) | Example-driven study notes (supplementary, not a replacement for SPEC). |
| [`launch/BAI-DANG-FACEBOOK.md`](launch/BAI-DANG-FACEBOOK.md) | Communications draft (not normative technical documentation). |

## 8. Conventions and project documents

- Every `vis` code block in the design docs must run (checked by `./vis-dev doc-examples`), except blocks listed in [`doc-examples-allow.txt`](doc-examples-allow.txt).
- Project control documents (QUEUE, DECISIONS, reports) live in [`../agent/`](../agent/).
- Conflicts are resolved in this order: code + tests → `SPEC-lex.md`/`SPEC.md` → `agent/DECISIONS.md` and compatibility docs → guides.
