<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript documentation (English)

[Tiếng Việt (canonical)](../README.md) · **English** · [日本語](../ja/README.md) · [简体中文](../zh/README.md) · [한국어](../ko/README.md)

## Scope

This is the English mirror of the ViScript documentation. Vietnamese is the canonical authoring language; English, Japanese, Chinese, and Korean core guides are maintained alongside it. Normative documents live at the root of `docs/`.

## Recommended reading order

| Step | Document | Purpose |
|---|---|---|
| 1 | [Getting started](guide/getting-started.md) | Installation, first program, CLI exit codes and limitations. |
| 2 | [Syntax tour](tour.md) | Core language concepts: types, `Option`/`Result`, `enum`/`match`, traits, concurrency. |
| 3 | [CLI reference](cli.md) | Command surface, common flags, exit codes. |
| 4 | [Standard library overview](stdlib-overview.md) | Standard library module map (`main`: `595` functions / `35` modules after `ST-1449`; `v0.15.0`: `594/35`; historical `v0.14.0`: `565/34`, `v0.13.0`: `502/34`, `v0.12.0`: `461/29`). |
| 5 | [Web guide tour](guide/tour.md) | 23 runnable lessons (shared web page source). |
| 6 | [Common errors](guide/common-errors.md) | Exit codes and frequent fixes (shared web page source). |

## Normative references

- Language specification: [`../SPEC.md`](../SPEC.md)
- Lexical specification: [`../SPEC-lex.md`](../SPEC-lex.md)
- Compatibility contract: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)
- Vietnamese documentation catalog: [`../README.md`](../README.md)

## Notes

- Current documented release: `v0.15.0` (2026-12-21; hardening & production readiness, additive, no breaking changes; `select:` channels/tasks/timer/else/guards, `Error.kind`/`code`/context, 26 `std/sync` functions, `defer` trap LIFO, iterative Drop + `CycleTracker` `ref`, stream `zip`/`try_*`/`flat_map`, `VIS_SSRF_GUARD`, HTTP SSE/drain/adaptive poll/signals + cooperative cancellation, plugin runtime fuel/memory + stress, profile/REPL/bench/fmt/lint/test fixtures, wasm gzip-9 1,335,798 B, `API-STD = 594/35`; historical `v0.14.0 = 565/34` time types, `v0.13.0 = 502/34`, `v0.12.0 = 461/29`). See [`../vi/nang-cap-0.14-len-0.15.md`](../vi/nang-cap-0.14-len-0.15.md).
- Upgrade guide `0.14` → `v0.15.0` (2026-12-21; Vietnamese; no `vis migrate`): [`../vi/nang-cap-0.14-len-0.15.md`](../vi/nang-cap-0.14-len-0.15.md). Historical `0.13` → `v0.14.0`: [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md). Historical `0.12` → `v0.13.0`: [`../vi/nang-cap-0.12-len-0.13.md`](../vi/nang-cap-0.12-len-0.13.md).
- The [browser playground](https://viscript.vifast.org/en/playground) runs ViScript via WebAssembly without local installation.
- Japanese, Chinese, and Korean mirrors live in `../ja/`, `../zh/`, and `../ko/`.
