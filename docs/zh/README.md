<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript 文档（简体中文）

[Tiếng Việt](../README.md) · [English](../en/README.md) · [日本語](../ja/README.md) · **简体中文** · [한국어](../ko/README.md)

## 范围

本页面提供 ViScript 文档的简体中文入口（索引）。本文档用于导读，不构成规范性规范本身。

## 建议阅读顺序

| 步骤 | 文档 | 目的 |
|---|---|---|
| 1 | [快速开始](guide/getting-started.md) | 安装、运行第一个程序、CLI 退出码约定。 |
| 2 | [语法导览](tour.md) | 类型、`Option`/`Result`、`enum`/`match`、trait、并发等核心概念。 |
| 3 | [CLI 参考](cli.md) | 命令体系与常用参数。 |
| 4 | [标准库概览](stdlib-overview.md) | 标准库模块总览（`v0.14.0` 为 565 个函数 / 34 个模块；历史 `v0.13.0` 为 502/34，`v0.12.0` 为 461/29）。 |
| 5 | [Web 导览](guide/tour.md) | 23 节即点即跑课程（与网页共用原稿）。 |
| 6 | [常见错误](guide/common-errors.md) | 退出码与常见修复（与网页共用原稿）。 |

## 规范性参考

- 语言规范：[`../SPEC.md`](../SPEC.md)
- 词法规范：[`../SPEC-lex.md`](../SPEC-lex.md)
- 兼容性契约：[`../COMPATIBILITY.md`](../COMPATIBILITY.md)

## 说明

- 当前文档对应发布版本：`v0.14.0`（2026-12-19；增量版本、无兼容性破坏；一等时间类型 `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime`、新增 63 个 `std/time` 函数、`API-STD = 565/34`、DST gap/fold 策略、IANA tzdb + 原生目标内置 33 时区回退、TOML local date/time/local date-time；历史 `v0.13.0 = 502/34` 引入真正 `ref[T]`/`weak[T]`、`defer`、插件 ABI v3、强制 `cap[Env]`/`cap[Term]`、`vis lint`/JUnit/SARIF/snapshot/profile、REPL/LSP auto-import、惰性 stream、derives、IANA/DST 等；`v0.12.0 = 461/29`）。中文版位于 `docs/zh/`，英文版位于 `docs/en/`，越南语正本见 `docs/README.md`。详见 [`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md)。
- `0.13` → `v0.14.0` 升级指南（2026-12-19 发布，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md)。历史 `0.12` → `v0.13.0`：[`../vi/nang-cap-0.12-len-0.13.md`](../vi/nang-cap-0.12-len-0.13.md)。
- 可通过[浏览器 Playground](https://viscript.vifast.org/zh/playground) 在无需本地安装的情况下以 WebAssembly 方式运行 ViScript。
- 完整文档目录（以越南语为正本）见 [`../README.md`](../README.md)。
