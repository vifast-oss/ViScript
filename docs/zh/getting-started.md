<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 快速开始

[Tiếng Việt](../getting-started.md) | [English](../en/getting-started.md) | [日本語](../ja/getting-started.md) | **简体中文** | [한국어](../ko/getting-started.md)

## 使用 `visup` 安装

Linux / macOS：

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

Windows（PowerShell）：

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
.\install.ps1
```

`visup` 会下载官方发行版、验证其 SHA-256、安装 `vis`
和 `visup`，并将它们加入你的 `PATH`。无需安装 Rust。
重复运行同一行命令即可更新这两个工具。

## 你的第一个程序

创建 `hello.vis`：

```vis
let name = "ViScript"
print("你好，{name}！")
```

运行它：

```sh
vis run hello.vis
```

输出：`你好，ViScript！`

## 日常命令

```sh
vis check hello.vis   # 类型检查（不运行）
vis fmt hello.vis     # 输出格式化源码到 stdout（保存用 --write）
vis test              # 运行当前项目的测试
vis new myapp         # 生成新项目脚手架
```

交互式 REPL（v2）支持多行代码块，并会打印表达式
结果：

```sh
vis repl
```

## 退出码

| 代码 | 含义 |
|---|---|
| 0 | 正常运行结束 |
| 1 | `main` 返回 `Err`，或某个检查命令失败 |
| 2 | 运行前的语法/类型错误、命令用法错误，或能力拒绝（`VS0604`） |
| 3 | 无法强制执行沙箱内核（能力拒绝为 `2`/`VS0604`） |
| 4 | `--sandbox-check` 无法读取 LSM 状态 |
| 101 | 运行时陷阱（`VS05xx`）：断言失败、除以零、索引越界、预算超限 |
| 130 | REPL 中 Ctrl-C |

注意：`fn main() -> int` 返回 `3` 时退出码仍为 `0`——返回的整数
不是退出码。只有 `main` 返回 `Result::Err` 才产生退出码 `1`。

## 诊断语言

诊断默认使用越南语。用 `--lang zh` 切换（也可用
`VIS_LANG=zh`，或在 `vis.toml` 中写 `[diagnostics] lang = "zh"`）：

```sh
vis run --lang zh hello.vis
vis explain VS0412   # 解释错误代码
```

## `v0.8.0` 的已知限制

- macOS 二进制尚未经 Apple 公证；如果 Gatekeeper 拦截了
  浏览器下载，请用以下命令清除 quarantine 隔离标记：
  `xattr -d com.apple.quarantine <path-to-vis>`。
- 自 `ST-873`（`main`）起，Windows 上的 CSPRNG 使用 `ring::rand::SystemRandom`（`windows-csprng` 特性）；未启用该特性的环境仍以 `VS0604` 拒绝。
- `visup update` 跟随配置的频道（默认 stable）。
