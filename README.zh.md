<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
<p align="center">
  <img src="resources/brand/viscript-icon.svg" alt="ViScript" width="104" height="104">
</p>

<p align="center">
  🇻🇳 <a href="README.md">Tiếng Việt</a> · 🇬🇧 <a href="README.en.md">English</a> · 🇯🇵 <a href="README.ja.md">日本語</a> · 🇨🇳 <strong>简体中文</strong> · 🇰🇷 <a href="README.ko.md">한국어</a>
</p>

# ViScript

**现代、安全且开箱即用的编程语言--语法简洁如 Python，静态类型检查如 Rust，并支持以越南语命名与给出诊断信息。**

版本：**`v0.8.0`** · 当前公开版本（2026-12-17） · 上一版 <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.7.0" target="_blank" rel="noopener noreferrer"><code>v0.7.0</code></a> · 无指针、无 `unsafe`、无类继承 · 一条 `vis run` 命令即可运行。

立即在网页上试用（playground、REPL、迷你游戏与 23 课导览）：<a href="https://viscript.vifast.org/" target="_blank" rel="noopener noreferrer">https://viscript.vifast.org/</a> · 从 <a href="https://github.com/vifast-oss/ViScript/releases/latest" target="_blank" rel="noopener noreferrer">GitHub Releases</a> 下载最新发行版。

---

## 1. 安装

最快的方式是安装版本管理器 **`visup`**--它自动下载官方发行版、强制验证 SHA-256，并安装 `vis` 命令（无需安装 Rust 或自行编译）。

### Linux 与 macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

安装程序会自动安装 `visup`、下载 stable 频道最新的工具链并设为默认。打开新终端以获得新的 `PATH`（安装程序按 `$SHELL` 选择 `~/.zshrc` 或 `~/.bashrc`/`~/.profile`，并打印加载命令），或为当前终端添加 `export PATH="$HOME/.vis/bin:$PATH"`。随时重新运行上面同一行命令即可同时更新 `visup` 与工具链（`visup self update` + `visup update stable`）。

### Windows（PowerShell）

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

*（运行 `install.ps1` 后重新打开 PowerShell 以获得新的 `PATH`，或将 `$env:USERPROFILE\.vis\bin` 加入 `PATH`。重新运行上面两行命令即可更新。）*

> **第一次使用 ViScript？** 阅读[快速开始](docs/zh/getting-started.md)--从安装到第一个程序只需 5 分钟，并附退出码表与你需要了解的真实限制。

### 安装后检查

```sh
vis --version     # vis 0.8.0
visup --version   # visup 0.8.0 (+net-sig) (+embedded-key 6b8cd006…)
```

### VS Code 扩展（可选）

从 <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.8.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.8.0</code></a> 下载 `viscript-0.8.0.vsix` 并安装，即可获得语法高亮、自动补全（包括 `.` 之后）、跳转到定义，以及通过 `vis lsp` 即时报错：

```sh
code --install-extension viscript-0.8.0.vsix
```

> **离线安装或直接下载二进制：** 见 <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.8.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.8.0</code></a> 的发行文件、[`docs/VISUP.md`](docs/VISUP.md) 说明，或[从源码编译](#编译从源码)。macOS 二进制尚未经 Apple 正式签名；若浏览器下载时被 Gatekeeper 拦截，请用 `xattr -d com.apple.quarantine <到-vis-的路径>` 清除隔离标记。

---

## 2. 60 秒内上手

### 方式 1--直接运行一个 `.vis` 文件

创建 `hello.vis`：

```python title="ViScript"
let name = "ViScript"
print("你好，{name}！")
```

运行：

```sh
vis run hello.vis
```

```text
你好，ViScript！
```

### 方式 2--在 REPL 中直接试用

```sh
vis repl
```

输入表达式即可立即运行；用 `:type <表达式>` 查看类型，`:help` 查看命令，`:quit` 退出。

**无需安装，在浏览器中试用**：用 `bin/vis-web-build --apply` 打包 playground，然后在浏览器打开 `web/dist/`（playground 在标签页内运行 WASM，并内置 [`web/server/static/examples.json`](web/server/static/examples.json) 中的课程）。

### 方式 3--创建一个完整项目

```sh
vis new my-app
cd my-app
vis run               # 运行程序（vis.toml 中的 entry `src/main.vis`）
vis check             # 不运行，只检查语法和类型
vis test              # 运行测试套件（tests/smoke.vis）
vis bench             # 运行 bench fn 基准测试
vis fmt --write .     # 统一源代码格式
```

### 日常用法补充

传递命令行参数--把参数放在 `--` 之后，程序通过 `main(args: list[str])` 接收：

```python title="ViScript"
fn main(args: list[str]):
    let name = args.get(0) ?? "朋友"
    print("你好，{name}！")
```

```sh
vis run hello.vis -- 小明
vis hello.vis -- 小明            # 自动路由：等同于 `vis run hello.vis -- 小明`
```

快速运行一段代码：`vis run -e '<代码>'` 就地运行源码，无需建文件、也不用字节码缓存：

```sh
vis run -e 'print("你好，ViScript！")'
vis run --interp -e 'print(1 + 2)'   # HIR 解释器引擎（参考/调试）
```

脚本文件第一行的 `#!...` 会被当作 `#` 注释跳过，因此可用 shebang 直接执行：

```python title="ViScript"
#!/usr/bin/env vis
fn main():
    print("直接运行")
```

```sh
chmod +x hello.vis
./hello.vis
```

默认 `vis run`/`vis test`/`vis bench` 运行在**字节码 VM** 上（比解释引擎快 4–19 倍，会自动缓存字节码供后续运行）。加 `--interp` 则用 HIR 解释器（参考/调试引擎）运行。旧标志 `--vm` 已移除（作为未知标志拒绝，退出码 2）。

```sh
vis run hello.vis
vis run --interp hello.vis   # 参考引擎（较慢）
```

用 `cap[...]` 权限安全读写文件。自 `v0.1.0` 起，ViScript **默认开启权限保护（`--strict-caps`）**：程序未经在 `main` 上声明 `cap[...]` 权限不得自行读写文件或调用网络：

```python title="ViScript"
use std/fs

fn main(data: cap[Dir] @ p"./data") -> Result[(), Error]:
    let content = fs.read("./data/notes.txt")?
    print(content)
    Ok(())
```

当已有 `./data/notes.txt` 时即可运行；也可通过 `--grant` 扩大 `data` 的权限根（此处为 `.`，使代码中的 `./data/...` 路径仍在 cap 内）：

```sh
vis run read.vis --grant data=.
```

运行前检查程序需要哪些权限：`vis run --dry read.vis`。快速试写脚本时可用 `--no-strict-caps` 暂时关闭检查（或用 `--audit-caps` 仅打印警告）。在 Linux 上加 `--sandbox` 可开启基于 Landlock 的文件系统隔离。

即时理解与修复错误：所有编译或运行时错误都带有明确的代码 `VSxxxx`，例如：

```text
prog.vis:3:7: error VS0414: 运算符 `+`：`str` 与 `int` 类型/单位不匹配
```

用以下命令查阅详细解释（支持越南语、English、日本語、简体中文、한국어）：

```sh
vis explain VS0412
vis explain --lang en VS0412
vis explain --list
```

包管理（`vis add`、`vis pkg`）与版本管理（`visup`）：

```sh
vis add <name>[@<req>]          # 添加到 vis.toml + vis.lock 并下载到仓库
vis add github:user/repo@v0.2.0 # 直接从 GitHub 添加（无需 registry）
vis remove <name>               # 移除包并更新 vis.lock
vis sync                        # 将 vis.toml + vis.lock 同步到 $VIS_HOME/store
vis update                      # 在现有约束范围内更新
vis pkg vendor                  # 复制到 ./vendor 供离线环境使用
vis pkg verify                  # 校验 manifest/tree（有签名时也校验签名）
vis pkg pack | publish | keygen # 打包、发布到 Sparse Index、生成密钥

visup install stable            # 从 visup-channel2 频道安装工具链
visup check                     # 检查频道是否有新版本
visup update                    # 更新（已是最新则幂等）
visup self update               # 更新 visup 自身
visup doctor                    # 诊断 VIS_HOME/工具链/shim
visup show                      # 显示正在使用的 vis 版本
```

`visup` 的全部数据位于单一 `$VIS_HOME`（默认 `~/.vis`）；在 `vis.toml` 中用
`[toolchain] vis = "..."` 固定项目工具链。详见 [`docs/VISUP.md`](docs/VISUP.md)。

---

## 3. 语法速览

以下每段代码都是完整的 ViScript 程序（已由 `test/readme-examples.py` 自动检查）--复制到 `.vis` 文件后运行 `vis run` 即可。

### 变量（`let`、`var`）、函数与条件

```python title="ViScript"
let name = "小明"     # let：不可变（不能重新赋值）
var age = 17          # var：可变
age += 1

fn grade(score: float) -> str:
    if score >= 8.0:
        "优秀"
    elif score >= 6.5:
        "良好"
    else:
        "继续努力"

print("你好 {name}（{age} 岁） - {grade(8.5)}")
```

```text
你好 小明（18 岁） - 优秀
```

> 函数体最后一行自动成为返回值（无需 `return`）。用 4 个空格缩进。

### 循环、列表、集合 `set`、`map` 与 `stream`

```python title="ViScript"
for i in 0..3:
    print("第 {i} 轮")

let xs = [1, 2, 3, 4]
print(xs.map(x => x * 2))
print(xs.filter(x => x > 2).sum())

let seen = set{1, 2, 2, 3}
print(seen.len(), seen.has(2))

let scores = {"小安": 8.5, "小明": 7.0}
print(scores["小安"], scores.keys())

# stream[T]：惰性拉取处理（无中间列表）
let result = xs.stream().filter(x => x % 2 == 0).map(x => x * 10).collect()
print(result)
```

```text
第 0 轮
第 1 轮
第 2 轮
[2, 4, 6, 8]
7
3 true
8.5 [小安, 小明]
[20, 40]
```

> `0..3` 是 `0, 1, 2`；要包含 `3` 请写 `0..=3`。

### 记录（`type`）、`enum`、`match` 与 `trait` / `dyn Trait`

```python title="ViScript"
type Student:
    name: str
    score: float = 0.0

enum Shape:
    Circle(r: float)
    Square(side: float)

fn area(s: Shape) -> float:
    match s:
        Shape.Circle(r): 3.14 * r * r
        Shape.Square(c): c * c

trait Describe:
    fn describe(self) -> str

impl Describe for Student:
    fn describe(self) -> str:
        "{self.name}: {self.score}"

let s1 = Student(name: "小安", score: 8.5)
let s2 = s1 with score: 9.0
let group: list[dyn Describe] = [s1, s2]
for x in group:
    print(x.describe())
print(area(Shape.Circle(2.0)))
```

```text
小安: 8.5
小安: 9
12.56
```

> 没有 `class` 也没有继承。`with` 在不修改旧记录的前提下新建一条记录；`match` 必须穷尽所有分支。

### 可能缺失的值（`T?`）与错误处理（`Result`）

```python title="ViScript"
fn divide(a: int, b: int) -> Result[int, str]:
    if b == 0:
        return Err("除以零")
    Ok(a // b)

fn main():
    let xs = [10, 20, 30]
    let o = xs.get(1)            # Some(20)
    if let Some(v) = o:
        print("有 {v}")
    print(xs[9]? ?? -1)          # 安全索引返回 T?，默认 -1

    print(divide(10, 2))
    print(divide(10, 0))

    let r = divide(10, 0)
    let result = r else err:
        print("错误：{err}")
        return
    print(result)
```

```text
有 20
-1
Ok(5)
Err(除以零)
错误：除以零
```

> `/` 始终返回 `float`（`7 / 2 == 3.5`）；`//` 整除（`7 // 2 == 3`）。可用 `int(x)` / `float(x)` 转换数字类型，或用 `str.parse_int` / `str.parse_float` 解析字符串。

### 内置度量单位与 JSON

```python title="ViScript"
use std/json

type Loan:
    name: str
    amount: int

print(1kb + 1kib)     # 大小：混合单位（如 1kb + 1h）是编译错误
print(2h + 30m)       # 时长

let k = Loan(name: "书", amount: 80000)
let text = json.encode(k) else err:
    print("encoding 错误：{err}")
    return
print(text)
print(json.decode(text))
```

```text
2.02kb
2h30m
{"name":"书","amount":80000}
Ok(Obj({"name": Str(书), "amount": Num(80000)}))
```

### 并发：`async`、`spawn` 与通道 `chan`

```python title="ViScript"
async fn put(ch: Chan[int], v: int) -> ():
    let _ = ch.send(v)

fn main():
    let ch = chan[int](0)       # 会合通道（无缓冲）
    let w = spawn put(ch, 42)
    let got = ch.recv() ?? 0
    let _ = await w
    print(got)
```

```text
42
```

### 在文件中直接写测试

```python title="ViScript"
fn add(a: int, b: int) -> int:
    a + b

test fn add_positive():
    assert add(1, 2) == 3

test fn add_negative():
    assert add(-1, -2) == -3
```

运行 `vis test add.vis`：

```text
TAP version 13
1..2
ok 1 - add_positive
ok 2 - add_negative
```

---

## 4. 支持平台与标准库

| 平台 | 支持等级（`v0.8.0`） |
|---|---|
| **Linux `x86_64`** | **Tier 1**--有 `.tar.gz` 包、`visup`、Landlock `--sandbox` |
| **Windows `x86_64`** | **Tier 1**--有 `.zip` 包、`visup.exe`（按路径 `FsGuard` 检查权限，无 Landlock）；自 `v0.7.0` 起 CSPRNG `crypto.*` 使用 `ring::rand::SystemRandom`（`windows-csprng` 特性；旧版本以 `VS0604` 拒绝） |
| **macOS `arm64` 与 `x86_64`** | **Tier 1**--有 `.tar.gz` 包、`visup`（无 Landlock；x86_64 版已在 Rosetta 下冒烟测试） |
| **WASI（`wasm32-wasip1`）** | 带预打开（preopen）范围的运行器（`vis-host-wasm`） |

**标准库（`API-STD = 461`，29 个模块，`v0.8.0`；`v0.7.0` 冻结 457）** — 完整签名见 `vis doc --std` 或 [`docs/thu-vien-chuan.md`](docs/thu-vien-chuan.md)。

| 模块 | 要点 |
|---|---|
| `std.fs` | 读写/JSON/行，`remove_dir`/`remove_all`，`copy_all`/`replace`，`read_raw`/`write_raw`(`bytes`)，`read_lines_stream`，`temp_*` |
| `std.path` | join/normalize/parts，`is_absolute`/`extension`/`file_name` |
| `std.str` | 查找/切片/替换，`parse_*_or`，Unicode 标量 `slice`，`escape_html` |
| `std.list` | map/filter/reduce/sort/group_by/partition，`insert`/`dedup`/`sum_by`/`slice`/`get_or` 等 |
| `std.map` | get/insert/remove/keys/values，`invert`/`filter`/`from_entries`/`values_sorted` |
| `std.json` | decode/encode，path/pointer，`merge_patch`，NDJSON 行流 |
| `std.time` | UTC ISO-8601，`format`/`parse_with`，`sleep_ms`，duration/weekday，`monotonic_ns` |
| `std.crypto` | SHA-256/512，HMAC，`ct_eq`，`random_bytes`/`random_token`/`uuid_v4`（CSPRNG） |
| `std.hash` | CRC-32 IEEE |
| `std.net` | TCP connect/listen/read/write（受 cap） |
| `std.http` | HTTP/1.1 keep-alive + HTTP/2，TLS，`gzip`；client+server（`serve`/`serve_once`） |
| `std.sqlite` | 参数化查询，`row_maps`/`as_*`，`transaction` |
| `std.math` | f64/i64，`gcd/lcm/is_prime`，`clamp_int`，三角/双曲 |
| `std.base64` | 标准 + URL-safe，`encode_bytes`/`decode_bytes` |
| `std.env` | get/has/vars/os/arch/home_dir/temp_dir/get_or/require/parse |
| `std.io` | eprint/eprintln/is_tty/read_stdin |
| `std.rand` | 有种子 PRNG（确定性，非 CSPRNG） |
| `std.url` | encode/decode/parse/parse_query/build_query/join |
| `std.csv` | RFC 4180 parse/encode，column/records，自定义分隔符，`stream` |
| `std.regex` | is_match/find/replace/split/captures（`regex-lite`） |
| `std.proc` | run/run_with/run_out，`spawn`/`spawn_with`（timeout/idle/stderr），pid/exit |
| `std.bytes` | 真实 `bytes`：slice/concat/hex/list，endian 读写，`get` |
| `std.toml` | 子集 decode/encode（表/数组表/inline table） |
| `std.args` | CLI spec 解析为 `Json`（支持 `--k=v`/短标志组合） |
| `std.log` | debug/info/warn/error/with_fields，`VIS_LOG_LEVEL/FORMAT` |
| `std.ini` | 扁平 INI parse/encode |
| `std.semver` | is_valid/compare（SemVer 2.0.0） |
| `std.bit` | band/bor/bxor/bnot/shl/shr/ushr |
| `std.term` | supports_color/paint/table/width |

各模块要点（凝缩）：`std.fs` 含 read_json/write_json、remove_dir/remove_all 等文件与目录操作；`std.str` 在 Unicode 标量上做 `slice` 并提供 `parse_*_or` 回退解析；`std.list`/`std.map` 提供 `insert`、`dedup`、`sum_by`、`reduce`、`slice`、`invert`、`from_entries` 等集合操作；`std.json` 提供 NDJSON 与 `get_path`/`set_path`/`merge_patch` 等助手；`std.http` 支持 HTTP/1.1 keep-alive 与 HTTP/2、TLS、`gzip` 及 `serve`；`std.time` 输出 UTC ISO-8601 并支持自定义 `format` 与 `parse_duration`；`std.crypto` 提供 SHA-256/SHA-512、HMAC、恒时比较与随机令牌（CSPRNG：Unix 用 `/dev/urandom`，Windows 经 `windows-csprng` 特性用 `ring`，WASI 以 `VS0604` 拒绝）；`std.regex` 经 `regex-lite` 提供查找、捕获组与替换；`std.proc` 仅以 argv 方式运行外部程序（`run_out`/`run_with_out` 返回 `ProcOut{code:int, stdout:str, stderr:str}` 记录）。完整函数签名见仓库 `agent/API-STD.txt`（`main` 共 461 个函数、29 个模块）。

延伸阅读：[`CHEAT-SHEET-ViScript.md`](CHEAT-SHEET-ViScript.md)、[`web/server/static/content/examples/`](web/server/static/content/examples/) 与 [`web/server/static/content/examples/README.md`](web/server/static/content/examples/README.md)、[`docs/VISUP.md`](docs/VISUP.md)、[`docs/BENCHMARKS.md`](docs/BENCHMARKS.md)、[`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md)（`v0.8.0` 公开稳定契约，2026-12-17 发行）、[`docs/SPEC.md`](docs/SPEC.md) 与 [`docs/SPEC-lex.md`](docs/SPEC-lex.md)、[`editors/vscode/README.md`](editors/vscode/README.md)。

---

## 编译从源码

若你希望直接从源码仓库构建（需要 **Rust `1.100.1`**--仓库已通过 [`rust-toolchain.toml`](rust-toolchain.toml) 锁定版本，可在 <a href="https://rustup.rs" target="_blank" rel="noopener noreferrer">rustup.rs</a> 安装）：

```sh
git clone https://github.com/vifast-oss/ViScript.git
cd ViScript
./vis run web/server/static/content/examples/xin-chao.vis
```

在 Windows 上，本节的 `sh` 命令请在 **Git Bash** 或 **WSL** 中运行（PowerShell 无法直接执行 `./` 形式的 sh 脚本）。

打包发行二进制（不含内部测试二进制）：

```sh
./bin/vis-release
```

### 仓库结构与贡献

- `crates/`--主工作区中的 24 个 Rust crate（`v0.8.0`，2026-12-17 发行），五层 DAG 架构，0 个 `unsafe`。
- `vis-host-wasm/`--WASI 运行器（`wasm32-wasip1`）的独立工作区。
- `bin/`--开发与发行工具（`vis`、`vis-dev`、`vis-release`、`vis-targets` 等）。
- `docs/`、`web/server/static/content/examples/`、`test/`、`editors/vscode/`--规范、示例、测试集与 VS Code 扩展。

提交 PR 前，请运行必过门禁 `./vis-dev gate --fast`，并阅读 [`CONTRIBUTING.md`](CONTRIBUTING.md) 与 [`AGENTS.md`](AGENTS.md)。README 中的 ViScript 代码块使用带标题的围栏 `python title="ViScript"` 以便 GitHub 临时高亮，并由 `python3 test/readme-examples.py` 自动检查。

## 许可证

源码采用双许可 **MIT OR Apache-2.0** 发行。

[`resources/brand/`](resources/brand/) 中的 Logo、字标与品牌资源**不**属于上述两种许可证范围--见 [`TRADEMARKS.md`](TRADEMARKS.md)。
