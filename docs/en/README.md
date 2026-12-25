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
| 4 | [Standard library overview](stdlib-overview.md) | Standard library module map (`main` towards `v0.40.0`: `657` functions / `35` modules; historical `v0.39.0`: `654/35`, `v0.38.0`: `648/35`, `v0.37.0`: `643/35`, `v0.36.0`: `642/35`, `v0.35.0`: `641/35`, `v0.34.0`: `640/35`, `v0.33.0`: `639/35`, `v0.32.0`: `637/35`, `v0.31.0`: `635/35`, `v0.30.0`: `632/35`, `v0.29.0`: `630/35`, `v0.28.0`: `627/35`, `v0.27.0`: `624/35`, `v0.26.0`: `621/35`, `v0.25.0`: `618/35`, `v0.24.0`: `615/35`, `v0.23.0`: `612/35`, `v0.22.0`: `610/35`, `v0.21.0`: `608/35`, `v0.20.0`: `605/35`, `v0.19.0`: `603/35`, `v0.18.0`: `601/35`, `v0.17.0`: `599/35`, `v0.16.0`: `597/35`, `v0.15.0`: `594/35`, `v0.14.0`: `565/34`, `v0.13.0`: `502/34`, `v0.12.0`: `461/29`). |
| 5 | [Web guide tour](guide/tour.md) | 23 runnable lessons (shared web page source). |
| 6 | [Common errors](guide/common-errors.md) | Exit codes and frequent fixes (shared web page source). |

## Normative references

- Language specification: [`../SPEC.md`](../SPEC.md)
- Lexical specification: [`../SPEC-lex.md`](../SPEC-lex.md)
- Compatibility contract: [`../COMPATIBILITY.md`](../COMPATIBILITY.md)
- Vietnamese documentation catalog: [`../README.md`](../README.md)

## Notes

- Current documented release: `v0.39.0` (2026-12-25; `bytes.is_ascii_*` ASCII classification, additive, no breaking changes; 6 predicates — `is_ascii_hexdigit`/`is_ascii_lowercase`/`is_ascii_uppercase`/`is_ascii_control`/`is_ascii_graphic`/`is_ascii_punctuation`, non-empty per Rust `u8::is_ascii_*`; binary-safe, `API-STD = 654/35`; historical `v0.38.0 = 648/35` `bytes.is_ascii*`, `v0.37.0 = 643/35` `bytes.split_terminator`, `v0.36.0 = 642/35` `bytes.split_inclusive`, `v0.35.0 = 641/35` `bytes.rsplitn`, `v0.34.0 = 640/35` `bytes.count_ignore_ascii_case`, `v0.33.0 = 639/35` `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case`, `v0.32.0 = 637/35` `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`, `v0.31.0 = 635/35` `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`, `v0.30.0 = 632/35` `bytes.splitn`/`replace_n`, `v0.29.0 = 630/35` `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end`, `v0.28.0 = 627/35` `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches`, `v0.27.0 = 624/35` `bytes.last_index_of`/`contains`/`count`, `v0.26.0 = 621/35` `bytes.trim`/`trim_start`/`trim_end`, `v0.25.0 = 618/35` `bytes.rsplit`/`replace_first`/`replace_last`, `v0.24.0 = 615/35` `bytes.join`/`split_once`/`rsplit_once`, `v0.23.0 = 612/35` `bytes.split`/`replace`; no `vis migrate`).
- Upgrade guide `0.39` → `v0.40.0` (release candidate 2026-12-26; Vietnamese; no `vis migrate`): [`../vi/nang-cap-0.39-len-0.40.md`](../vi/nang-cap-0.39-len-0.40.md). Previous `0.38` → `v0.39.0` (2026-12-25; Vietnamese; no `vis migrate`): [`../vi/nang-cap-0.38-len-0.39.md`](../vi/nang-cap-0.38-len-0.39.md). Previous `0.37` → `v0.38.0` (2026-12-25; Vietnamese; no `vis migrate`): [`../vi/nang-cap-0.37-len-0.38.md`](../vi/nang-cap-0.37-len-0.38.md). Previous `0.36` → `v0.37.0` (2026-12-25; Vietnamese; no `vis migrate`): [`../vi/nang-cap-0.36-len-0.37.md`](../vi/nang-cap-0.36-len-0.37.md). Previous `0.35` → `v0.36.0` (2026-12-25; Vietnamese; no `vis migrate`): [`../vi/nang-cap-0.35-len-0.36.md`](../vi/nang-cap-0.35-len-0.36.md). Previous `0.34` → `v0.35.0` (2026-12-25; Vietnamese; no `vis migrate`): [`../vi/nang-cap-0.34-len-0.35.md`](../vi/nang-cap-0.34-len-0.35.md). Previous `0.33` → `v0.34.0` (2026-12-25; Vietnamese; no `vis migrate`): [`../vi/nang-cap-0.33-len-0.34.md`](../vi/nang-cap-0.33-len-0.34.md). Previous `0.32` → `v0.33.0`: [`../vi/nang-cap-0.32-len-0.33.md`](../vi/nang-cap-0.32-len-0.33.md). `0.31` → `v0.32.0`: [`../vi/nang-cap-0.31-len-0.32.md`](../vi/nang-cap-0.31-len-0.32.md). `0.30` → `v0.31.0`: [`../vi/nang-cap-0.30-len-0.31.md`](../vi/nang-cap-0.30-len-0.31.md). `0.29` → `v0.30.0`: [`../vi/nang-cap-0.29-len-0.30.md`](../vi/nang-cap-0.29-len-0.30.md). `0.28` → `v0.29.0`: [`../vi/nang-cap-0.28-len-0.29.md`](../vi/nang-cap-0.28-len-0.29.md). `0.27` → `v0.28.0`: [`../vi/nang-cap-0.27-len-0.28.md`](../vi/nang-cap-0.27-len-0.28.md). `0.26` → `v0.27.0`: [`../vi/nang-cap-0.26-len-0.27.md`](../vi/nang-cap-0.26-len-0.27.md). `0.25` → `v0.26.0`: [`../vi/nang-cap-0.25-len-0.26.md`](../vi/nang-cap-0.25-len-0.26.md). `0.24` → `v0.25.0`: [`../vi/nang-cap-0.24-len-0.25.md`](../vi/nang-cap-0.24-len-0.25.md). `0.23` → `v0.24.0`: [`../vi/nang-cap-0.23-len-0.24.md`](../vi/nang-cap-0.23-len-0.24.md). `0.22` → `v0.23.0`: [`../vi/nang-cap-0.22-len-0.23.md`](../vi/nang-cap-0.22-len-0.23.md). `0.21` → `v0.22.0`: [`../vi/nang-cap-0.21-len-0.22.md`](../vi/nang-cap-0.21-len-0.22.md). `0.20` → `v0.21.0`: [`../vi/nang-cap-0.20-len-0.21.md`](../vi/nang-cap-0.20-len-0.21.md). `0.19` → `v0.20.0`: [`../vi/nang-cap-0.19-len-0.20.md`](../vi/nang-cap-0.19-len-0.20.md). `0.18` → `v0.19.0`: [`../vi/nang-cap-0.18-len-0.19.md`](../vi/nang-cap-0.18-len-0.19.md). `0.17` → `v0.18.0`: [`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md). Historical `0.16` → `v0.17.0`: [`../vi/nang-cap-0.16-len-0.17.md`](../vi/nang-cap-0.16-len-0.17.md). Historical `0.15` → `v0.16.0`: [`../vi/nang-cap-0.15-len-0.16.md`](../vi/nang-cap-0.15-len-0.16.md). Historical `0.14` → `v0.15.0`: [`../vi/nang-cap-0.14-len-0.15.md`](../vi/nang-cap-0.14-len-0.15.md). Historical `0.13` → `v0.14.0`: [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md).
- The [browser playground](https://viscript.vifast.org/en/playground) runs ViScript via WebAssembly without local installation.
- Japanese, Chinese, and Korean mirrors live in `../ja/`, `../zh/`, and `../ko/`.
