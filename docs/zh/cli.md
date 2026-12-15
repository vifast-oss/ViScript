<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# CLI 参考

[Tiếng Việt](../cli.md) | [English](../en/cli.md) | [日本語](../ja/cli.md) | **简体中文** | [한국어](../ko/cli.md)

| 命令 | 用途 |
|---|---|
| `vis run <file.vis>` | 在 VM 上运行程序（默认；用 `--interp` 选择 HIR 解释器） |
| `vis run -e "<code>"` | 运行一行程序 |
| `vis check <file.vis>` | 不运行而做类型检查；打印 `VSxxxx` 代码 |
| `vis test` | 运行项目测试（项目内为 `tests/`/`test/`，仓库根为 `test/sem`） |
| `vis bench` | 测量 `bench fn` 微基准 |
| `vis fmt <file.vis>` | 输出格式化源码到 stdout（`--write` 就地写入，`--check` 仅验证） |
| `vis repl` | 交互式 REPL v2（多行代码块、表达式结果） |
| `vis doc [path\|--std]` | 生成项目文档（`--format md\|json\|html`、`--out`、`--module`、`--public-only`） |
| `vis explain VS0412` | 解释错误代码 |
| `vis new <name> [--template bin\|lib\|cli\|http\|etl]` | 生成新项目脚手架（`vis.toml`、`src/`、`tests/smoke.vis`） |
| `vis init [--lib\|--bin]` | 在当前目录初始化 `vis.toml` + `.gitignore` |
| `vis add` / `remove` / `sync` / `update` | 管理包（`vis.toml` + `vis.lock` v4、`$VIS_HOME/store/pkg`） |
| `vis pkg ...` | 包管理 |
| `vis bundle ...` | 生成可分发包 |
| `vis lsp` | 语言服务器（供 VS Code 扩展使用） |
| `vis watch ...` | 文件变化时重新运行 |

## 诊断语言

三种等价方式，优先级从高到低：

1. 命令行上的 `--lang vi|en|ja|zh|ko`
2. `VIS_LANG` 环境变量
3. `vis.toml` 中的 `[diagnostics] lang = "en"`

无效或缺失的值回退到越南语（`vi`）。

## 能力

程序在其能力头中声明所需的环境能力（例如文件或
网络访问）。原生运行默认以
`--strict-caps` 强制执行这些能力；被拒绝的操作以 `VS0604` 失败，
退出码为 2。`--grant` 可在单次运行中放宽某个特定能力。Web
playground 完全不授予文件系统、网络、进程或 SQLite 能力
——该边界位于浏览器宿主中，因此那里没有标志可以解除
它。

## 退出码

`0` 正常 · `1` `main` 返回 `Err` 或检查命令（`check`/`fmt --check`/`test`）失败 ·
`2` 语法/类型/权限错误或命令用法错误 · `3` 无法强制执行沙箱内核 ·
`4` `--sandbox-check` 无法读取 LSM 状态 · `101` 运行时陷阱（`VS05xx`） · `130` REPL 中 Ctrl-C。
