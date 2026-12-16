<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript documentation (English)

[Full Vietnamese docs](../README.md) · **English** · [日本語](../ja/README.md) · [简体中文](../zh/README.md) · [한국어](../ko/README.md)

New here? Follow this order:

| Step | Document | What you get |
|---|---|---|
| 1 | [Getting started](getting-started.md) | Install with `visup`, run your first program, the exit-code table |
| 2 | [Syntax tour](tour.md) | Variables, types, units, `Option`/`Result`, `enum`/`match`, traits, concurrency |
| 3 | [CLI reference](cli.md) | Every `vis` command and the `--lang` / capability flags |
| 4 | [Standard library overview](stdlib-overview.md) | Map of the 29 modules / 461 functions (`v0.8.0`; v0.7.0 froze 457) |

You can also try everything in the browser without installing anything:
the [playground](https://viscript.vifast.org/en/playground) runs the
same language in WebAssembly, with diagnostics in English.

The normative specification is [`../SPEC.md`](../SPEC.md) (and the lexical
spec [`../SPEC-lex.md`](../SPEC-lex.md)); these guides are introductions, not
the spec. Release `v0.7.0` froze the public standard-library API at
The `v0.7.0` release froze 457 functions across 29 modules; `v0.8.0` (current, 2026-12-17) ships 461 (`API-STD = 461`, 29 modules; 420 at the `v0.6.0` release).
