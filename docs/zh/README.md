<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript 文档（简体中文）

[Tiếng Việt](../README.md) | [English](../en/README.md) | [日本語](../ja/README.md) | **简体中文** | [한국어](../ko/README.md)

初次接触？请按以下顺序阅读：

| 步骤 | 文档 | 内容 |
|---|---|---|
| 1 | [快速开始](getting-started.md) | 使用 `visup` 安装、运行你的第一个程序、退出码表 |
| 2 | [语法导览](tour.md) | 变量、类型、单位、`Option`/`Result`、`enum`/`match`、trait、并发 |
| 3 | [CLI 参考](cli.md) | 每个 `vis` 命令以及 `--lang` / 能力标志 |
| 4 | [标准库概览](stdlib-overview.md) | 29 个模块 / 461 个函数的地图（`v0.8.0`；v0.7.0 冻结为 457） |

你也可以不安装任何东西，直接在浏览器中试用全部内容：
[playground](https://viscript.vifast.org/zh/playground) 在 WebAssembly 中运行
同一种语言，并以简体中文显示诊断信息。

规范性规范为 [`../SPEC.md`](../SPEC.md)（以及词法规范
[`../SPEC-lex.md`](../SPEC-lex.md)）；这些指南是入门介绍，不是
规范本身。发行版 `v0.7.0` 已冻结公开标准库 API，为
`v0.7.0` 发行版冻结为 29 个模块中的 457 个函数（此前 `v0.6.0` 发行版为 27 个模块 420 个函数）；当前公开版 `v0.8.0`（2026-12-17）为 461 个函数（`API-STD = 461`，29 个模块）。
