<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript documentation (English)

[Tiếng Việt](../README.md) · **English** · [日本語](../ja/README.md) · [简体中文](../zh/README.md) · [한국어](../ko/README.md)

## Scope

This page provides a curated English entry point to ViScript documentation. It is an introductory index, not a normative specification.

## Recommended reading order

| Step | Document | Purpose |
|---|---|---|
| 1 | [Getting started](getting-started.md) | Installation, first program, and CLI exit-code conventions. |
| 2 | [Syntax tour](tour.md) | Core language concepts: types, `Option`/`Result`, `enum`/`match`, traits, concurrency. |
| 3 | [CLI reference](cli.md) | Command surface and commonly used flags. |
| 4 | [Standard library overview](stdlib-overview.md) | Module map for the standard library (461 functions / 29 modules, `v0.10.0`). |

## Normative references

- Language specification: [`../SPEC.md`](../SPEC.md)
- Lexical specification: [`../SPEC-lex.md`](../SPEC-lex.md)
- Compatibility contract: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)

## Notes

- Current documented release: `v0.10.0` (2026-12-18; conformance/safety fixes after `v0.9.0`, `API-STD = 461/29` unchanged). `v0.9.0` (2026-12-18) froze the public surface at 461 / 29; `v0.8.0` (2026-12-17) provided 461 / 29 after `v0.7.0` froze 457 / 29. See [`../nang-cap-0.9-len-0.10.md`](../nang-cap-0.9-len-0.10.md).
- The [browser playground](https://viscript.vifast.org/en/playground) runs ViScript via WebAssembly without local installation.
- For the complete (Vietnamese-first) documentation catalog, see [`../README.md`](../README.md).
