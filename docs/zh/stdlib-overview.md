<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 标准库概览

[Tiếng Việt](../thu-vien-chuan.md) · [English](../en/stdlib-overview.md) · [日本語](../ja/stdlib-overview.md) · **简体中文** · [한국어](../ko/stdlib-overview.md)

`main` 在 ST-975/VD-922 后为 **29 个模块中的 462 个函数**。发行版 `v0.7.0` 已冻结公开标准库 API，为 **29 个模块中的 457 个函数**（新增 `std/bit`、`std/term`，包含 `fs.read_raw`/`write_raw`、`proc.run_out`/`run_with_out` + `ProcOut`、流式 I/O、Windows CSPRNG；此前 `v0.6.0` 发行版为 27 个模块 420 个函数）。
完整签名列表在仓库中生成到 `agent/API-STD.txt`，Web
[参考页面](https://viscript.vifast.org/zh/guide/reference)
带有过滤框呈现该列表。

模块将 `std.*` 命名空间分组：参数、集合、字符串、
数字、时间、IO、文件系统、网络、进程、SQLite、JSON/TOML、
正则表达式、加密辅助函数等。可能失败的函数返回
`Result[T, Error]`。

## 内置方法

`Option` 与 `Result` 共享一个 20 方法核心——`map`、`and_then`、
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
