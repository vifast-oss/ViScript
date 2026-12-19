<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 标准库概览

[Tiếng Việt](../README.md) · [English](../en/stdlib-overview.md) · [日本語](../ja/stdlib-overview.md) · **简体中文** · [한국어](../ko/stdlib-overview.md)

`main`（`v0.12.0`）的标准库（`v0.12.0` 仅调整架构/错误模型/文档，API 不变）： API 包含 **31 个模块、469 个函数**（含 `std/text` — Unicode 规范化/casefold/字素/词数，以及 `std/compress` — gzip/zlib、解压上限 64 MiB）。`v0.7.0` 将公开 API 冻结为 457 个函数/29 个模块；`v0.8.0` 新增 `proc.spawn_with`、`bytes.get`、`list.get_or`、`base64.encode_bytes`、`base64.decode_bytes`，并移除 `path.is_abs`（请使用 `path.is_absolute`）。完整签名列表生成于仓库中的 `agent/API-STD.txt`，Web [参考页面](https://viscript.vifast.org/zh/guide/reference)提供可过滤的查阅界面。

模块按 `std/...` 命名空间分组：参数、集合、字符串、
数字、时间、IO、文件系统、网络、进程、SQLite、JSON/TOML、
正则表达式、加密辅助函数等。可能失败的函数返回
`Result[T, Error]`。

## 内置方法

`Option` 与 `Result` 共享一个 23 方法核心——`map`、`and_then`、
`unwrap_or`、`ok_or`、`context`、……——因此缺失与失败无需
`null` 或异常即可组合。列表、字符串、映射、集合、流与字节各有
其内置方法：

```vis
let xs = [1, 2, 3, 4]
print(xs.map(x => x * x).filter(x => x > 5).sum())
print("  hello  ".trim().upper())
```

```vis
let name: str? = Some("An")
print(name.unwrap_or("朋友"))
```

## 读取输入

```vis
use std/io

io.eprint("你的名字？ ")
let name = match io.read_line():
    Ok(s): s.trim()
    Err(e): "朋友"
print("你好，{name}！")
```

在 Web 上，改为在 playground 的输入框中输入；每一行
对应一次 `io.read_line()` 调用。
