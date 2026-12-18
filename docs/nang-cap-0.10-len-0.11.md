<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Upgrade from `0.10` to `0.11.0`

`v0.11.0` (2026-12-18) is a documentation and web-architecture release after `v0.10.0`: **no stdlib
function is added, removed, or changed** (`API-STD = 461` functions / **29 modules**), and
`API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`),
`size_of::<Value>() == 32`, 0 `unsafe`, and 0 new Cargo dependencies all stay unchanged. There is
**no `vis migrate`**; only the bytecode cache label changes to
`0.11.0+v011-2026-12-18-0.11-docs-en-cleanup` (old cache is invalidated automatically).

## 1. English-first documentation

- The root [`README.md`](../README.md) is now the English README. The Vietnamese README moved to
  [`README.vi.md`](../README.vi.md); `README.en.md` was removed as a duplicate.
- [`docs/README.md`](README.md) is the English documentation index. The English core set
  (`getting-started.md`, `cli.md`, `tour.md`, `stdlib-overview.md`) now lives at the root of
  `docs/`; translations are organized under `docs/vi/`, `docs/ja/`, `docs/zh/`, and `docs/ko/`.
  The former `docs/en/` directory was removed.
- Vietnamese long-form guides keep their existing file names under `docs/` as legacy references;
  internal links were updated to the new locations.

## 2. English-first website

- `/` now serves **English**. Vietnamese moved to `/vi/`; Japanese, Chinese, and Korean remain at
  `/ja/`, `/zh/`, `/ko/`. Old `/en/...` URLs redirect (301) to the English root paths.
- Language auto-detection still prefers an explicit saved choice (`vis-lang` cookie), then IP
  country, then browser language; the final fallback is now `en` instead of `vi`. Only the default
  English pages auto-redirect; explicit language URLs are never redirected.
- The browser playground and reference pages follow the same layout and `hreflang` metadata.

## 3. Redundant web components removed

- The server-side Markdown content pipeline (`web/server/lib/markdown.vis`,
  `web/server/lib/content.vis`, `web/server/markdown-smoke.vis`) and the duplicated
  `web/server/static/content/<lang>/guide/*.md` sources were removed. Pages already contain their
  complete content in static HTML; SSR now only injects lesson code, JSON-LD, and localized UI
  strings.
- `test/web-sync-check.py` now validates the static HTML sources (headings/meta/lesson order/
  internal links/reference API parity) without maintaining a second Markdown copy.

## 4. What you need to do

1. No changes to `vis.toml`, `vis.lock`, or `.vis` sources. Run `vis check` / `vis test` as usual.
2. Bytecode cache rebuilds automatically due to the new `PHIEN_BAN` label; optionally run
   `vis cache --clear`.
3. Update saved links or bookmarks that pointed at `/en/...` (they redirect to `/...`) or at old
   `docs/cli.md` / `docs/getting-started.md` Vietnamese paths (now `docs/vi/cli.md` and
   `docs/vi/getting-started.md`; English primary at `docs/cli.md` / `docs/getting-started.md`).
4. Compiler diagnostics still default to `vi` for compatibility; select English with `--lang en`,
   `VIS_LANG=en`, or `[diagnostics] lang = "en"` in `vis.toml`.

## 5. Invariants toward `1.0.0`

`v0.11.0` keeps the public surface frozen at `v0.9.0`: `API-STD 461/29`, `API-CODES 59`,
`VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4, `size_of::<Value>() == 32`, CLI exit
codes, `Option`/`Result`/data-error semantics, Module v2.1 + three visibility levels and `.visb`
v2 bundles. See [`COMPATIBILITY.md`](COMPATIBILITY.md) for the full contract.
