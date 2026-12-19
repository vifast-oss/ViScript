<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 标准库概览

[Tiếng Việt](../README.md) · [English](../en/stdlib-overview.md) · [日本語](../ja/stdlib-overview.md) · **简体中文** · [한국어](../ko/stdlib-overview.md)

`main`（公开发布版为 `v0.12.0`，未发布的 `0.13.0` 正在开发）：已发布的 `v0.12.0` API 为 **29 个模块、461 个函数**，而 `main` 为 **34 个模块、500 个函数**。`v0.7.0` 将公开 API 冻结为 457 个函数/29 个模块；`v0.8.0` 新增 `proc.spawn_with`、`bytes.get`、`list.get_or`、`base64.encode_bytes`、`base64.decode_bytes`，并移除 `path.is_abs`（请使用 `path.is_absolute`）。完整签名列表生成于仓库中的 `agent/API-STD.txt`，Web [参考页面](https://viscript.vifast.org/zh/guide/reference)提供可过滤的查阅界面。

## `main` 新增内容（0.13.0 开发中，尚未发布）

- **`std/text`**（4 个函数）：`text.normalize(s, form)` 执行完整 Unicode 规范化（NFC/NFD/NFKC/NFKD，非法形式返回 `Err(Error)`）；`text.casefold(s)` 是完整 Unicode CaseFolding 的**近似**实现（Unicode 小写化加 `ß`/`ẞ` → `ss`、`ς` → `σ`；不合并 `ﬁ`/`ﬀ` 等连字及罕见兼容类）；`text.graphemes(s)` 是 UAX #29 的**近似**分割（组合标记、变体选择符、emoji 修饰符/标签、ZWJ、区域指示符国旗对、CRLF；已知限制包括 Hangul jamo、Indic conjunct 重排、特殊 keycap 与 GB9c，可能比标准 UAX #29 分出更多簇）；`text.word_count(s)` 按 Unicode 空白分词计数，不使用词法词典或断词规则。
- **`std/compress`**（4 个函数）：`compress.gzip_encode`/`gzip_decode`（RFC 1952；解码使用 `MultiGzDecoder`，接受串联的多个 gzip 成员）与 `compress.zlib_encode`/`zlib_decode`（RFC 1950）作用于 `bytes`。为防 zip 炸弹，解压输出上限为 **64 MiB**（`COMPRESS_MAX_OUTPUT_BYTES`）；数据损坏或超限返回 `Err(Error)`，不会 panic。
- **`std/coll`**（5 个函数）：`coll.sorted_insert(xs, item)`、`coll.sorted_remove(xs, item)`、`coll.merge_sorted(a, b)` 返回 `Result[list[T], Error]`（列表未升序、出现 `NaN`、不可比较的值或超过列表上限 ⇒ `Err(Error)`；`merge_sorted` 稳定，相等元素先取 `a`）；`coll.rotate_left(xs, n)`/`coll.rotate_right(xs, n)` 返回 `list[T]`（按长度取模旋转，负 `n` 反向，空表 ⇒ `[]`，不会 panic）。
- **`std/testing`**（6 个函数）：`testing.assert_eq`、`assert_ne`、`assert_true`、`assert_false`、`assert_ok`、`assert_err` 返回 `Result[(), Error]`（成功为 `Ok(())`，失败返回数据 `Err(Error)`，**不 panic/trap**；消息以深度/长度上限安全格式化为紧凑形式）。
- **`std/shell`**（6 个纯函数，不执行 shell）：`shell.quote_posix`、`quote_windows`、`join_posix`、`join_windows`、`split_posix`、`split_windows` 均返回 `Result[..., Error]`，遇到 NUL ⇒ `Err`。POSIX 引用安全字符集为 `[A-Za-z0-9_@%+=:,./-]`；Windows 引用遵循 `CommandLineToArgvW`/MSVCRT（不是 `cmd.exe` 转义）；`split_posix` 不做展开/命令替换，也不处理续行/glob/`~`；`split_windows` 只按空格/制表符分割。
- **现有模块在 `main` 的新增**：`std/time` 新增 `parse_rfc3339`、`format_rfc3339`、`format_rfc3339_offset`、`add_ms`、`start_of_day`、`now_rfc3339`（必须带 `Z`/`±HH:MM` 偏移，最大 ±23:59；小数秒截断到毫秒；年份 `0000..=9999`；**尚未支持 IANA 时区/DST**）；`std/net` 新增 `udp_bind`、`udp_local_addr`、`udp_send_to`、`udp_recv_from`、`udp_close`、`resolve`（UDP 句柄 `U<n>`，`max_bytes` 为 1..=65507，`timeout_ms = 0` 表示阻塞，非 UTF-8 ⇒ `Err`；`cap[Net]` 适用于 bind/send/resolve）；`std/crypto` 新增 `blake3(str) -> str` 与 `blake3_bytes(list[int]) -> Result[str, Error]`（32 字节 hex，纯 Rust；尚未提供 keyed/derive/XOF/SIMD）；`std/toml` 支持将 RFC 3339 offset date-time 解码/编码为规范化字符串（尚不支持 local date/time/local date-time）。

- **`main` 上的能力强制与插件 ABI**：在严格能力模式（默认 `--strict-caps`，或程序声明了任意 cap）下强制实施 `cap[Env]`/`cap[Term]`：`env.get`/`has`/`get_or`/`require` 需要匹配的 `cap[Env]`（`@ "NAME"` 允许列表，或裸写/`@ "*"` 允许所有变量），`env.vars` 仅返回允许的变量，`std/term.*` 与 `io.is_tty`/`io.read_line`/`io.read_stdin` 需要 `cap[Term]`；缺失时以 `VS0604` trap，消息仅列出变量名。`env.parse`、`io.eprint`/`eprintln`、`print`/stdout、`std/log` 不需要 `cap[Term]`。插件 ABI 现为 `VIS_PLUGIN_ABI_V3 = 3`（兼容 V1/V2；manifest v3 支持 `timeout_ms`/`memory_max`/`fuel`；`fuel` 已解析但尚未在运行时强制，`memory_max` 仅做静态检查，bytes streaming 尚未实现，WASI 仍只授予 `cap[Dir]`）。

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
