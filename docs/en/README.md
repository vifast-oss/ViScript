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
| 4 | [Standard library overview](stdlib-overview.md) | Standard library module map (`main` after `ST-1489`: `603` functions / `35` modules; `v0.18.0`: `601/35`; historical `v0.17.0`: `599/35`, `v0.16.0`: `597/35`, `v0.15.0`: `594/35`, `v0.14.0`: `565/34`, `v0.13.0`: `502/34`, `v0.12.0`: `461/29`). |
| 5 | [Web guide tour](guide/tour.md) | 23 runnable lessons (shared web page source). |
| 6 | [Common errors](guide/common-errors.md) | Exit codes and frequent fixes (shared web page source). |

## Normative references

- Language specification: [`../SPEC.md`](../SPEC.md)
- Lexical specification: [`../SPEC-lex.md`](../SPEC-lex.md)
- Compatibility contract: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)
- Vietnamese documentation catalog: [`../README.md`](../README.md)

## Notes

- Current documented release: `v0.18.0` (2026-12-25; HTTP response bytes + base64 lookup, additive, no breaking changes; `http.get_resp_bytes`/`http.get_resp_bytes_timeout` binary GET returning `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` for every status, no redirect, H1/H2 sync + async reactor, `API-STD = 601/35`; `base64` decoding uses a 256-byte lookup table, A/B ~−76%; historical `v0.17.0 = 599/35` HTTP request bytes, `v0.16.0 = 597/35` binary HTTP/multipart, `v0.15.0 = 594/35` hardening & production readiness, `v0.14.0 = 565/34` time types, `v0.13.0 = 502/34`, `v0.12.0 = 461/29`). See [`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md).
- Upgrade guide `0.17` → `v0.18.0` (2026-12-25; Vietnamese; no `vis migrate`): [`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md). Previous `0.16` → `v0.17.0`: [`../vi/nang-cap-0.16-len-0.17.md`](../vi/nang-cap-0.16-len-0.17.md). Historical `0.15` → `v0.16.0`: [`../vi/nang-cap-0.15-len-0.16.md`](../vi/nang-cap-0.15-len-0.16.md). Historical `0.14` → `v0.15.0`: [`../vi/nang-cap-0.14-len-0.15.md`](../vi/nang-cap-0.14-len-0.15.md). Historical `0.13` → `v0.14.0`: [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md).
- The [browser playground](https://viscript.vifast.org/en/playground) runs ViScript via WebAssembly without local installation.
- Japanese, Chinese, and Korean mirrors live in `../ja/`, `../zh/`, and `../ko/`.
