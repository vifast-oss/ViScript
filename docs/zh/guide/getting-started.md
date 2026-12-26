<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript 入门指南

[Tiếng Việt](../../vi/guide/getting-started.md) · [English](../../en/guide/getting-started.md) · [日本語](../../ja/guide/getting-started.md) · **简体中文** · [한국어](../../ko/guide/getting-started.md)

## 1. 目标与适用范围

本文档系统说明 ViScript 的最低安装流程、首个程序的编译与运行方式、常用运维命令，以及入门阶段需要注意的若干限制。本文内容适用于 `v0.41.0` 稳定发行版（2026-12-25；仅打 `v0.41.0` 标签，不打 `1.0.0`）。

## 2. 前置条件

- 操作系统：Linux、macOS 或 Windows（PowerShell）。
- 用于下载安装器的网络工具（Linux/macOS 使用 `curl`；Windows 使用 PowerShell）。
- 使用预编译二进制发行版时，不要求预先安装 Rust 工具链。
- 对 `visup` 默认安装目录具有写入权限（Linux/macOS 为 `~/.vis/`）。

## 3. 安装流程

`visup` 安装器负责下载官方发行版、执行强制性的 SHA-256 校验和验证，然后将 `vis` 命令加入 `PATH`（除非显式传入 `--no-modify-path`）。

### 3.1. Linux 与 macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

安装器将依次执行以下操作：(i) 安装 `visup`；(ii) 下载 `stable` 通道的最新工具链；(iii) 将该版本设为默认版本。安装完成后，请打开一个新的终端会话以载入更新后的 `PATH`（安装器会根据 `$SHELL` 选择更新 `~/.zshrc`、`~/.bashrc` 或 `~/.profile`），或者在当前会话中手动导入环境变量：

```sh
export PATH="$HOME/.vis/bin:$PATH"
```

验证安装结果：

```sh
vis --version     # vis 0.41.0
visup --version   # visup 0.41.0
```

如需升级到最新版本，可重新执行上述安装命令（安装器会同时更新 `visup` 与工具链），也可执行：

```sh
visup update stable
visup default stable
```

### 3.2. Windows（PowerShell）

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

重新打开 PowerShell 以载入 `PATH`，随后使用 `vis --version` 进行验证。

平台说明：在 Windows 上，`crypto.random_bytes` / `random_token` / `uuid_v4` 使用 `ring::rand::SystemRandom`（通过 `windows-csprng` 特性启用）。在 WASI 环境或未启用相应特性的构建中，对上述接口的调用将触发 `VS0604` 陷阱。当前 WASI 运行时尚未在 Windows 上完成评估。

> **macOS：** 官方发行版同时提供 `arm64` 与 `x86_64` 资产，安装流程与上文相同。当前二进制文件尚未经 Apple 官方代码签名；若通过浏览器下载后被 Gatekeeper 拦截，可使用 `xattr -d com.apple.quarantine <vis-路径>` 移除隔离属性。对于离线安装场景，请使用 `--from-dir` / `-FromDir` 并指定包含对应平台二进制文件的目录。

## 4. 最小示例程序

创建文件 `hello.vis`：

```python
let name = "ViScript"
print("你好，{name}！")
```

执行程序：

```sh
vis run hello.vis
```

预期输出：

```text
你好，ViScript！
```

### 4.1. 跨语言迁移时应掌握的语义特征

- **不存在隐式 `null`：** 可能缺失的值通过 `T?` 类型显式表达，并通过 `Some` / `None` 进行显式处理。
- **数据/行为模型：** 数据使用 `type` 声明，行为通过 `impl` 附加；语言不采用类与继承机制。
- **并发模型：** 使用 `spawn` / `await` 与通道 `chan` 相结合的方式组织并发执行。
- **Unicode 标识符：** 变量名与函数名可使用带声调的越南语等 Unicode 字符。
- **模块命名空间：** 标准库模块使用 `std/*` 形式（例如 `use std/str`）；不要使用旧的点号形式 `std.str`。

按任务组织的交互式教程与示例见：<https://viscript.vifast.org/guide/tour>。

### 4.2. 快速试验

- REPL（无需创建文件）：运行 `vis repl`（输入 `:type <表达式>` 查看类型，输入 `:quit` 退出）。
- 浏览器 Playground：通过 `bin/vis-web-build --apply` 构建后打开 `web/dist/`（公开部署版本：<https://viscript.vifast.org/>）。

运行源码仓库中自带的示例（需要已克隆仓库）：

```sh
vis run web/server/static/content/examples/xin-chao.vis   # Xin chào, ViScript!
vis run web/server/static/content/examples/ham.vis        # Chào Minh, hẹn gặp lại! + 49
```

## 5. 常用运维命令

| 命令 | 功能说明 |
|---|---|
| `vis run <文件.vis>` | 编译并执行程序。 |
| `vis check <文件…>` | 执行语法与静态类型检查，不运行程序。 |
| `vis fmt <文件>` | 输出标准格式化结果（使用 `--write` 原地覆盖，使用 `--check` 进行检查）。 |
| `vis test` | 运行当前目录/项目的测试集。 |
| `vis watch <check\|run\|test> <文件…>` | 在文件或目录变更时自动重新执行（CI 场景可使用 `--once`）。 |
| `vis bundle <文件.vis> -o <输出.visb>` | 将多个源文件打包为单个 `.visb` 文件以便发布。 |
| `vis new <目录>` | 初始化示例项目（包含 `vis.toml`、`src/`、`tests/smoke.vis`）。 |
| `vis init [--lib\|--bin]` | 在现有目录中初始化 `vis.toml` 与 `.gitignore`。 |
| `vis doc <路径\|--std>` | 从 `##` 文档注释生成文档，或查询 `std/<module>` 标准库函数（`use std/<module>` + `<module>.<fn>`）。 |
| `vis explain <VSxxxx>` | 解释诊断代码。 |
| `vis --help` | 显示帮助信息（输出到 stdout，退出码为 0）。 |

## 6. 退出码约定

| 代码 | 运行语义 |
|---:|---|
| `0` | 成功完成。 |
| `1` | 存在诊断错误（check/编译器）、`main` 返回 `Result.Err`、测试失败，或 `fmt --check` 检测到需要格式化。 |
| `2` | CLI 用法错误（包括 `run` 时的语法/类型错误）或能力拒绝（`VS0604`）。 |
| `3` | 无法强制执行内核沙箱（能力拒绝情形为 `2` / `VS0604`）。 |
| `4` | `--sandbox-check` 无法读取 LSM 状态。 |
| `101` | 运行时陷阱（例如 `assert` 失败、除零）。 |
| `130` | 用户在 REPL 中通过 Ctrl-C 中断。 |

补充说明：当 `fn main() -> int` 返回 `3` 时，进程退出码仍为 `0`；`main` 返回的整数不会被解释为进程退出码。只有 `main` 返回 `Result.Err` 才会产生退出码 `1`。若需要以特定进程退出码终止程序，应使用 `std/proc` 模块提供的 `proc.exit(code)`。

## 7. 已知限制（需在使用中留意）

- **严格权限模式（strict-caps）为默认行为：** 程序只能在通过 `cap` 声明的范围内读取/写入文件或发起网络访问。在对任意文件进行快速试验时，可临时使用 `vis run --no-strict-caps <文件>`；使用 `use pkg/...` 的程序将收到警告。
- **按语句恢复的语法分析：** 解析器可在一次运行中报告多个相互独立的错误；建议按报告顺序依次修复。
- **`"..."` 字符串中的 JSON：** 字符 `{` 会开启插值，`:` 可能被解释为格式说明符；因此 `"{\"a\":1}"` 之类的表达式可能触发 `VS0412`。建议使用原始字符串 `r"""{"a":1}"""`，或对花括号进行转义 `"{{\"a\":1}}"`。
- **浮点数 `float` 比较：** `0.1 + 0.2 == 0.3` 的结果为 `false`；应采用误差阈值比较（例如 `math.abs(a - b) < 1e-6`）。`NaN == NaN` 的结果亦为 `false`。
- **整数 `int` 溢出：** `vis check` 可能仍然通过；但在执行阶段，溢出会触发 `VS0507` 陷阱（退出码 `101`）。应在运算前检查边界条件。
- **不支持 `int | str` 形式的联合类型：** 可使用 `enum` / `dyn Trait`，或拆分为不同函数（参见 [`han-che-ngon-ngu.md`](../../vi/han-che-ngon-ngu.md)）。
- **`for` 的可迭代范围：** 仅支持遍历 `list` / `set` / `map` / `str` / `range` / `stream`（以及 tuple）。`for i in n` 形式会报告 `VS0412`；应改用 `for i in 0..n:`。
- **macOS：** 见第 3.1 / 3.2 节中的说明。

## 8. 后续参考文档

- 可运行示例：[`web/server/static/content/examples/`](../../../web/server/static/content/examples/)（按任务组织的索引：[`README.md`](../../../web/server/static/content/examples/README.md)）。
- 标准库概览：[`stdlib-overview.md`](../stdlib-overview.md)。
- CLI 命令参考：[`cli.md`](../cli.md)。
- 错误处理：[`../xu-ly-loi.md`](../../vi/xu-ly-loi.md)。
- JSON 处理：[`../xu-ly-json.md`](../../vi/xu-ly-json.md)。
- 文件与路径处理：[`../xu-ly-tep.md`](../../vi/xu-ly-tep.md)。
- 分级学习路线：[`../xu-ly-lo-trinh.md`](../../vi/xu-ly-lo-trinh.md)。
- 端到端示例项目（CLI CSV→JSON）：[`../xu-ly-du-an-mau.md`](../../vi/xu-ly-du-an-mau.md)。
- 常见错误速查：[`../xu-ly-loi-thuong-gap.md`](../../vi/xu-ly-loi-thuong-gap.md)。
- 速查表：[`../xu-ly-cheat-sheet.md`](../../vi/xu-ly-cheat-sheet.md)。

其他专题指南（HTTP、SQLite、正则表达式、异步、安全、从 Python/JS/Rust 迁移等）见文档索引 [`README.md`](../README.md)。
