<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
<p align="center">
  <img src="resources/brand/viscript-icon.svg" alt="ViScript" width="104" height="104">
</p>

<p align="center">
  🇻🇳 <a href="README.md">Tiếng Việt</a> · 🇬🇧 <a href="README.en.md">English</a> · 🇯🇵 <a href="README.ja.md">日本語</a> · 🇨🇳 <strong>简体中文</strong> · 🇰🇷 <a href="README.ko.md">한국어</a>
</p>

# ViScript

**一门现代、安全、可立即投入使用的编程语言——语法简洁如 Python，具备 Rust 风格的静态类型检查，并支持以越南语进行命名与错误诊断。**

版本：**`0.91.0`**（当前公开发行版，2026-12-30） · 上一版本 <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.90.0" target="_blank" rel="noopener noreferrer"><code>v0.90.0</code></a> · 无指针、无 `unsafe`、无类继承 · 一条 `vis run` 命令即可运行。

立即在网页端试用（playground、REPL、迷你游戏与 23 课学习路径）：<a href="https://viscript.vifast.org/" target="_blank" rel="noopener noreferrer">https://viscript.vifast.org/</a> · 在 <a href="https://github.com/vifast-oss/ViScript/releases/latest" target="_blank" rel="noopener noreferrer">GitHub Releases</a> 下载最新发行版。

---

## 1. 安装

推荐的安装方式是使用版本管理器 **`visup`**。`visup` 会自动下载官方发行版、执行强制 SHA-256 校验，并安装 `vis` 命令行工具（无需预先安装 Rust，也无需自行编译）。

### Linux 与 macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

安装脚本将自动安装 `visup`，下载 stable 频道的最新工具链并将其设为默认。请打开新的终端会话以加载新的 `PATH`（安装脚本会根据 `$SHELL` 选择相应的 profile 文件：zsh 对应 `~/.zshrc`，bash 对应 `~/.bashrc`/`~/.profile`，并输出加载命令）；也可在当前终端中手动执行 `export PATH="$HOME/.vis/bin:$PATH"`。此后，随时重新执行上述同一条命令即可同时更新 `visup` 与工具链（等价于 `visup self update` + `visup update stable`）。

### Windows（PowerShell）

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

*（运行 `install.ps1` 后请重新打开 PowerShell 以加载新的 `PATH`，或将 `$env:USERPROFILE\.vis\bin` 加入 `PATH`。重新执行上述两行命令即可完成更新。）*

> **第一次使用 ViScript？** 建议阅读[快速开始](docs/zh/guide/getting-started.md)——从安装到运行第一个程序约需 5 分钟，文中同时给出退出码表与需要了解的实际限制。

### 安装后验证

```sh
vis --version     # vis 0.91.0
visup --version   # visup 0.91.0 (+net-sig) (+embedded-key 6b8cd006…)
```

### VS Code 扩展（可选）

从 <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.91.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.91.0</code></a> 下载 `viscript-0.91.0.vsix` 并安装，即可获得语法高亮、自动补全（包括 `.` 之后的成员补全）、跳转到定义，以及通过 `vis lsp` 提供的即时诊断：

```sh
code --install-extension viscript-0.91.0.vsix
```

> **离线安装或直接下载二进制文件：** 请参阅 <a href="https://github.com/vifast-oss/ViScript/releases/tag/v0.91.0" target="_blank" rel="noopener noreferrer">GitHub Release <code>v0.91.0</code></a> 中的发行资产、[`docs/VISUP.md`](docs/VISUP.md)，或下文的[从源码构建](#从源码构建)。macOS 二进制文件尚未经 Apple 官方代码签名；若通过浏览器下载后被 Gatekeeper 拦截，可执行 `xattr -d com.apple.quarantine <vis-路径>` 移除隔离标记。

---

## 2. 60 秒内上手

### 方式 1——直接运行一个 `.vis` 文件

创建 `chao.vis`：

```python title="ViScript"
let ten = "ViScript"
print("Xin chào, {ten}!")
```

运行：

```sh
vis run chao.vis
```

```text
Xin chào, ViScript!
```

### 方式 2——在 REPL 中直接试验

```sh
vis repl
```

输入表达式即可立即求值；使用 `:type <表达式>` 查看类型，`:help` 查看命令，`:quit` 退出。

**无需安装，在浏览器中试用**：使用 `bin/vis-web-build --apply` 构建 playground，然后在浏览器中打开 `web/dist/`（playground 在当前标签页内运行 WASM，并内置 [`web/server/static/examples.json`](web/server/static/examples.json) 中的课程示例）。

### 方式 3——创建一个完整项目

```sh
vis new ung-dung
cd ung-dung
vis run               # 运行程序（入口为 vis.toml 中的 `src/main.vis`）
vis check             # 仅检查语法与类型，不执行
vis test              # 运行测试套件（tests/smoke.vis）
vis bench             # 运行 bench fn 基准测试
vis fmt --write .     # 规范化源代码格式
```

---

## 3. 日常使用指南

### 传递命令行参数

将程序参数放在 `--` 之后，并通过 `main(args: list[str])` 接收：

```python title="ViScript"
fn main(args: list[str]):
    let ten = args.get(0) ?? "bạn"
    print("Xin chào, {ten}!")
```

```sh
vis run chao.vis -- Minh
vis chao.vis -- Minh            # 自动路由：等同于 `vis run chao.vis -- Minh`
```

### 快速运行一段内联代码

`vis run -e '<代码>'` 可直接执行内联源码，无需创建文件，也不使用字节码缓存：

```sh
vis run -e 'print("Xin chào, ViScript!")'
vis run --interp -e 'print(1 + 2)'   # HIR 解释器引擎（参考/调试）
```

脚本文件首行的 `#!...` 会被视为 `#` 注释并被忽略，因此可使用 shebang 直接执行：

```python title="ViScript"
#!/usr/bin/env vis
fn main():
    print("chạy trực tiếp")
```

```sh
chmod +x chao.vis
./chao.vis
```

### 字节码 VM（默认）与 `--interp`

默认情况下，`vis run`/`vis test`/`vis bench` 在**字节码 VM** 上执行（相较解释器引擎快 4–19 倍，并自动缓存字节码以加速后续运行）。添加 `--interp` 可切换为 HIR 解释器（参考/调试引擎）。旧标志 `--vm` 已移除（将被视为未知标志并以退出码 2 拒绝）。

```sh
vis run chao.vis
vis run --interp chao.vis   # 参考引擎（较慢）
```

### 使用 `cap[...]` 权限安全读写文件

自 `v0.1.0` 起，ViScript **默认启用权限保护（`--strict-caps`）**：程序在未于 `main` 上声明 `cap[...]` 权限的情况下，不得擅自读写文件或访问网络：

```python title="ViScript"
use std/fs

fn main(du_lieu: cap[Dir] @ p"./data") -> Result[(), Error]:
    let noi_dung = fs.read("./data/ghi-chu.txt")?
    print(noi_dung)
    Ok(())
```

当 `./data/ghi-chu.txt` 已存在时可直接运行；也可通过 `--grant` 扩大 `du_lieu` 的权限根（此处为 `.`，从而使代码中的 `./data/...` 路径仍位于该能力范围内）：

```sh
vis run doc.vis
vis run doc.vis --grant du_lieu=.
```

- 运行前检查程序所需权限：`vis run --dry doc.vis`。
- 编写快速试验脚本时，可临时使用 `--no-strict-caps` 关闭权限检查（或使用 `--audit-caps` 仅输出警告）。
- 自 `v0.13.0` 起强制实施 `cap[Env]`/`cap[Term]`：`env.get/has/get_or/require` 需要 `cap[Env] @ "NAME"`（或裸写/`@ "*"`），`env.vars` 按允许列表过滤，`std/term.*` 与 `io.is_tty`/`read_line`/`read_stdin` 需要 `cap[Term]`；缺失时以 `VS0604` trap（仅列出变量名）。
- 在 Linux 上，可附加 `--sandbox` 启用基于 Linux 内核 Landlock 的文件系统隔离层。

### 理解并即时修复错误

所有编译期与运行时错误均带有明确的 `VSxxxx` 错误码：

```text
bai.vis:3:7: error VS0414: toán tử `+`: `str` và `int` không cùng kiểu/đơn vị
```

可使用以下命令查看详细解释（支持 Tiếng Việt、English、日本語、简体中文、한국어 共 5 种语言）：

```sh
vis explain VS0412
vis explain --lang en VS0412
vis explain --list
```

### 包管理（`vis add`、`vis pkg`）与版本管理（`visup`）

```sh
vis add <ten>[@<phien-ban>]     # 添加到 vis.toml + vis.lock，并下载到本地 store
vis add github:user/repo@v0.2.0 # 直接从 GitHub 添加（无需 registry）
vis remove <ten>                # 移除包并更新 vis.lock
vis sync                        # 将 vis.toml + vis.lock 同步到 $VIS_HOME/store
vis update                      # 在现有约束范围内更新
vis pkg vendor                  # 复制到 ./vendor 以支持离线环境
vis pkg verify                  # 校验 manifest/tree（若存在签名则同时校验签名）
vis pkg pack | publish | keygen # 打包、发布到 Sparse Index、生成密钥

visup install stable            # 从 visup-channel2 频道安装工具链
visup check                     # 检查频道是否有新版本
visup update                    # 更新（已是最新时为幂等操作）
visup update --allow-downgrade  # 仅在明确需要时才允许降级（默认阻止降级）
visup self update               # 更新 visup 自身
visup self update --allow-downgrade  # 仅在明确需要时才允许 visup 自身降级
visup doctor                    # 诊断 VIS_HOME/工具链/shim
visup show                      # 显示当前正在使用的 vis 版本
```

`visup` 的全部数据存放于单一 `$VIS_HOME` 根目录（默认 `~/.vis`）；可在 `vis.toml` 中通过 `[toolchain] vis = "..."` 按项目固定工具链版本。详见 [`docs/VISUP.md`](docs/VISUP.md)。

安全与发布说明（`v0.45.0`）：`visup update`/`visup self update` 默认阻止降级，仅在显式指定 `--allow-downgrade` 时才允许降级。对于 `self update --from-file/--url`，当存在显式可信公钥时要求提供 `.sig`；当仅依赖内置公钥时，可按安全规则使用显式 `--sha256` 锚定（fail-closed）。发行资产打包流程支持 `bin/vis-release-assets --require-sign --sign` 以启用 fail-closed 签名要求；其中 `--require-sign` 是发布打包脚本参数，**不是** `visup` 标志。

### 常用命令速查

| 命令 | 用途 |
|---|---|
| `vis run [flags] <file.vis> [-- args…]` | 运行程序（默认 **VM**；支持 `-e <代码>`、`--interp`、`--stdin`、`--time`、`--grant`、`--dry`、`--sandbox`、`--workers N`） |
| `vis <file.vis\|.vish\|.visb> [-- args…]` | 自动路由为 `vis run` |
| `vis check [--stdin] [--json] <file…>` | 仅检查语法与类型，不执行 |
| `vis test [--interp] [--filter <name>] [path]` | 运行 `test fn` 与 fixture 套件（默认 **VM**） |
| `vis bench [--interp] [--filter <name>] [--list] [--json] [path]` | 对 `bench fn` 进行微基准测试（默认 **VM**，进程内计时） |
| `vis add <spec> … \| vis remove <name> \| vis sync \| vis update` | 添加/移除/同步/更新包（`vis.toml` + `vis.lock` v4） |
| `vis fmt [--write\|--check [--diff\|--stat\|--json\|--list]] <file\|dir>` | 格式化源代码（支持 `--normalize-space`、`--normalize-use`） |
| `vis new <dir> [--template bin\|lib\|http\|cli\|etl]` | 快速生成项目骨架（含 `vis.toml`、`.gitignore`、`src/`、`tests/smoke.vis`） |
| `vis init [--lib\|--bin]` | 在现有目录中初始化 `vis.toml` + `.gitignore`（不覆盖源码） |
| `vis watch [--once] <check\|run\|test> <file> [-- args…]` | 文件变更后自动重新执行（轮询 + debounce） |
| `vis bundle <file.vis> [-o out.visb] [--force]` | 将整个模块图打包为单个 `.visb` 文件 |
| `vis repl` | 打开逐行交互式执行环境 |
| `vis explain [--lang vi\|en\|ja\|zh\|ko\|all] <VSxxxx>` | 解释错误码的详细含义（5 种语言） |
| `vis doc <path\|--std> [--format md\|json\|html] [--out <dir>] [--module <name>] [--public-only]` | 从 `##` 文档注释生成 Markdown/JSON/HTML 文档，或查询 `std.*` |
| `vis pkg <command>` | 仓库发布与治理（`pack`、`publish`、`vendor`、`list`、`tree`、`outdated`、`verify`、`keygen`、`gc`） |
| `vis cache [--path\|--clear]` | 查看或清理字节码缓存 |
| `vis version [--json]` | 输出 `vis`/toolchain 版本（JSON 形式适用于 CI） |
| `vis plugin check\|run <plugin.wasm>` | 检查或运行 WASI 插件 |
| `vis lsp --stdio` | 为编辑器启动 Language Server |
| `vis doctor [--json]` | 检查环境信息与构建特性 |

---

## 4. 5 分钟语法速览

以下每段代码都是完整的 ViScript 程序（由 `test/readme-examples.py` 自动检查）——复制到 `.vis` 文件后执行 `vis run` 即可。

### 变量（`let`、`var`）、函数与条件

```python title="ViScript"
let ten = "Minh"      # let：不可变（不可重新赋值）
var tuoi = 17         # var：可变
tuoi += 1

fn xep_loai(diem: float) -> str:
    if diem >= 8.0:
        "Giỏi"
    elif diem >= 6.5:
        "Khá"
    else:
        "Cần cố gắng"

print("Chào {ten} ({tuoi} tuổi) - {xep_loai(8.5)}")
```

```text
Chào Minh (18 tuổi) - Giỏi
```

> 函数体最后一行表达式自动成为返回值（无需 `return`）。缩进使用 4 个空格。

### 循环、列表、集合 `set`、`map` 与 `stream`

```python title="ViScript"
for i in 0..3:
    print("lần {i}")

let ds = [1, 2, 3, 4]
print(ds.map(x => x * 2))
print(ds.filter(x => x > 2).sum())

let tap = set{1, 2, 2, 3}
print(tap.len(), tap.has(2))

let diem = {"An": 8.5, "Bình": 7.0}
print(diem["An"], diem.keys())

# stream[T]：惰性拉取处理（不创建中间列表）
let kq = ds.stream().filter(x => x % 2 == 0).map(x => x * 10).collect()
print(kq)
```

```text
lần 0
lần 1
lần 2
[2, 4, 6, 8]
7
3 true
8.5 [An, Bình]
[20, 40]
```

> `0..3` 表示 `0, 1, 2`；若要包含 `3`，请写作 `0..=3`。

### 记录（`type`）、`enum`、`match` 与 `trait` / `dyn Trait`

```python title="ViScript"
type HocSinh:
    ten: str
    diem: float = 0.0

enum Hinh:
    Tron(r: float)
    Vuong(canh: float)

fn dien_tich(h: Hinh) -> float:
    match h:
        Hinh.Tron(r): 3.14 * r * r
        Hinh.Vuong(c): c * c

trait Hien:
    fn hien(self) -> str

impl Hien for HocSinh:
    fn hien(self) -> str:
        "{self.ten}: {self.diem}"

let hs = HocSinh(ten: "An", diem: 8.5)
let hs2 = hs with diem: 9.0
let muc: list[dyn Hien] = [hs, hs2]
for x in muc:
    print(x.hien())
print(dien_tich(Hinh.Tron(2.0)))
```

```text
An: 8.5
An: 9
12.56
```

> 语言中没有 `class`，也没有继承。`with` 会在不修改旧记录的前提下创建新记录；`match` 必须穷尽所有分支。

### 可能缺失的值（`T?`）与错误处理（`Result`）

```python title="ViScript"
fn chia(a: int, b: int) -> Result[int, str]:
    if b == 0:
        return Err("chia cho 0")
    Ok(a // b)

fn main():
    let ds = [10, 20, 30]
    let o = ds.get(1)            # Some(20)
    if let Some(v) = o:
        print("có {v}")
    print(ds[9]? ?? -1)          # 安全索引返回 T?，默认值为 -1

    print(chia(10, 2))
    print(chia(10, 0))

    let r = chia(10, 0)
    let kq = r else err:
        print("lỗi: {err}")
        return
    print(kq)
```

```text
có 20
-1
Ok(5)
Err(chia cho 0)
lỗi: chia cho 0
```

> `/` 始终返回 `float`（`7 / 2 == 3.5`）；`//` 为整除（`7 // 2 == 3`）。可使用 `int(x)` / `float(x)` 进行数值类型转换，或使用 `str.parse_int` / `str.parse_float` 解析字符串。

### 内置度量单位与 JSON

```python title="ViScript"
use std/json

type Khoan:
    ten: str
    so_tien: int

print(1kb + 1kib)     # 大小：混合单位相加（例如 1kb + 1h）会在编译期报错
print(2h + 30m)       # 时长

let k = Khoan(ten: "Sách", so_tien: 80000)
let chuoi = json.encode(k) else err:
    print("lỗi mã hoá: {err}")
    return
print(chuoi)
print(json.decode(chuoi))
```

```text
2.02kb
2h30m
{"ten":"Sách","so_tien":80000}
Ok(Obj({"ten": Str(Sách), "so_tien": Num(80000)}))
```

### 使用 `async`、`spawn` 与通道 `chan` 进行并发

```python title="ViScript"
async fn gui(c: Chan[int], v: int) -> ():
    let _ = c.send(v)

fn main():
    let c = chan[int](0)        # 会合通道（无缓冲）
    let w = spawn gui(c, 42)
    let nhan = c.recv() ?? 0
    let _ = await w
    print(nhan)
```

```text
42
```

### 在同一文件中直接编写测试

```python title="ViScript"
fn cong(a: int, b: int) -> int:
    a + b

test fn cong_so_duong():
    assert cong(1, 2) == 3

test fn cong_so_am():
    assert cong(-1, -2) == -3
```

运行 `vis test cong.vis`：

```text
TAP version 13
1..2
ok 1 - cong_so_duong
ok 2 - cong_so_am
```

### 新手常见注意事项

| 容易混淆之处 | ViScript 中的正确写法 |
|---|---|
| 对 `let` 变量重新赋值 | `let` 不可变；需要修改时请使用 `var` |
| `1 < x < 10` | 应显式写作 `1 < x and x < 10` |
| `7 / 2` 得到整数 | `/` 始终返回 `float`（`3.5`）；整除请使用 `//`（`3`） |
| `ds[9]` 越界 | 使用 `ds[9]?` 或 `ds.get(9)` 返回 `T?`，而非触发 trap |
| `match` 缺少分支 | 必须覆盖所有分支，或添加 `_` |
| 访问文件时报 `VS0604` | `--strict-caps` 默认开启——请在 `main` 上声明 `cap[Dir]`，或在快速试验时使用 `--no-strict-caps` |

### 快速对照：ViScript ↔ Python ↔ Rust

| 任务 | ViScript | Python | Rust |
|---|---|---|---|
| 不可变/可变变量 | `let x = 1` / `var x = 1` | `x = 1` | `let x = 1;` / `let mut x = 1;` |
| 函数 | `fn f(x: int) -> int:` | `def f(x):` | `fn f(x: i64) -> i64 { }` |
| 条件 | `if` / `elif` / `else:` | 同左 | `if` / `else if` / `else` |
| 循环 | `for i in 0..3:` | `for i in range(3):` | `for i in 0..3 { }` |
| 集合 | `[1, 2]` / `set{1, 2}` / `{"a": 1}` | `[1, 2]` / `{1, 2}` / `{"a": 1}` | `vec![]` / `HashSet` / `HashMap` |
| 数据类型 | `type U:` / `enum S:` | `@dataclass` / `Enum` | `struct U` / `enum S` |
| 缺失值与错误 | `int?`, `None`, `??` / `Result[T, E]`, `?` | `int \| None` / `try/except` | `Option<i64>` / `Result<T, E>` |
| 字符串格式化 | `"Chào {ten}, {x:.2}"` | `f"Chào {ten}, {x:.2f}"` | `format!("Chào {ten}, {x:.2}")` |

---

## 5. 支持平台与标准库

| 平台 | 支持级别（`v0.21.0`） |
|---|---|
| **Linux `x86_64`** | **Tier 1**——提供 `.tar.gz` 包、`visup`，支持 Landlock `--sandbox` |
| **Windows `x86_64`** | **Tier 1**——提供 `.zip` 包、`visup.exe`（按路径进行 `FsGuard` 权限检查，不支持 Landlock）；`crypto.*` 的 CSPRNG 使用 `ring::rand::SystemRandom`（`windows-csprng` 特性，自 `v0.7.0` 起；更早版本以 `VS0604` 拒绝） |
| **macOS `arm64` 与 `x86_64`** | **Tier 1**——提供 `.tar.gz` 包、`visup`（不支持 Landlock；`x86_64` 版本已在 Rosetta 下完成 smoke 测试） |
| **WASI（`wasm32-wasip1`）** | 提供具有 preopen 范围限制的 runner（`vis-host-wasm`） |

**标准库（`API-STD = 685`，`v0.91.0` 为 36 个模块、685 个函数（无 API 变更）；历史 `v0.90.0`: 665/35; `v0.89.0` 为 665/35、`v0.88.0` 为 665/35、`v0.87.0` 为 665/35、`v0.86.0` 为 665/35、`v0.85.0` 为 665/35、`v0.84.0` 为 665/35、`v0.83.0` 为 665/35、`v0.82.0` 为 665/35、`v0.81.0` 为 665/35、`v0.80.0` 为 665/35、`v0.79.0` 为 665/35、`v0.78.0` 为 665/35、`v0.77.0` 为 665/35、`v0.76.0` 为 665/35、`v0.75.0` 为 665/35、`v0.74.0` 为 665/35、`v0.73.0` 为 665/35、`v0.72.0` 为 665/35、`v0.71.0` 为 665/35、`v0.70.0` 为 665/35、`v0.69.0` 为 665/35、`v0.68.0` 为 665/35、`v0.67.0` 为 665/35、`v0.66.0` 为 665/35、`v0.65.0` 为 665/35、`v0.64.0` 为 665/35、`v0.63.0` 为 665/35、`v0.62.0` 为 665/35、`v0.61.0` 为 665/35、`v0.60.0` 为 665/35、`v0.59.0` 为 665/35、`v0.58.0` 为 665/35、`v0.57.0` 为 665/35、`v0.56.0` 为 665/35、`v0.55.0` 为 665/35、`v0.54.0` 为 665/35、`v0.53.0` 为 665/35、`v0.52.0` 为 665/35、`v0.51.0` 为 665/35、`v0.50.0` 为 665/35、`v0.49.0` 为 665/35、`v0.48.0` 为 665/35、`v0.43.0` 为 665/35、`v0.42.0` 为 663/35、`v0.41.0` 为 661/35、`v0.40.0` 为 657/35，`v0.39.0` 为 654/35，`v0.38.0` 为 648/35，`v0.37.0` 为 643/35，`v0.36.0` 为 642/35，`v0.35.0` 为 641/35，`v0.34.0` 为 640/35，`v0.33.0` 为 639/35，`v0.32.0` 为 637/35，`v0.31.0` 为 635/35，`v0.30.0` 为 632/35，`v0.29.0` 为 630/35，`v0.28.0` 为 627/35，`v0.27.0` 为 624/35，`v0.26.0` 为 621/35，`v0.25.0` 为 618/35，`v0.24.0` 为 615/35，`v0.23.0` 为 612/35，`v0.22.0` 为 610/35，`v0.21.0` 为 608/35，`v0.20.0` 为 605/35，`v0.19.0` 为 603/35，`v0.18.0` 为 601/35，`v0.17.0` 为 599/35，`v0.16.0` 为 597/35、`v0.15.0` 为 594/35、`v0.14.0` 为 `565/34`、`v0.13.0` 为 `502/34`、`v0.12.0` 为 `461/29`）**——可通过 `vis doc --std` 或 [`docs/zh/stdlib-overview.md`](docs/zh/stdlib-overview.md) 查阅完整签名。

| 模块 | 主要能力 |
|---|---|
| `std/fs` | 读写文件，`read_json`/`write_json`/`write_lines`，`remove_dir`/`remove_all`，`copy_all`/`replace`，`read_raw`/`write_raw`（`bytes`），`read_lines_stream`，`temp_dir`/`temp_file` |
| `std/path` | join/normalize/parts，`is_absolute`/`extension`/`file_name` |
| `std/str` | 查找/切分/替换，`parse_*_or`，`remove_prefix`/`remove_suffix`，按 Unicode 标量的 `slice`，`is_alphabetic`，`escape_html` |
| `std/list` | `map/filter/reduce/sort/group_by/partition`，`insert`/`dedup`/`sum_by`/`take_last`/`drop_last`/`repeat`/`split_at`/`slice`，`min_max`/`first`/`last`/`stdev`/`count`/`get_or` |
| `std/map` | `get`/`insert`/`remove`/`keys`/`values`/`entries`，`invert`/`filter`/`from_entries`/`values_sorted` |
| `std/json` | `decode`/`encode`，`get_path`/`set_path`/`remove_path`/pointer，`merge_patch`，`decode_lines`/`encode_lines`（NDJSON） |
| `std/time` | 85 个函数：UTC ISO-8601，`format`/`parse_with`，`sleep_ms`（同步），`parse_duration`/`format_duration`，`weekday`/`add_days`/`parts`，`monotonic_ns`；`v0.13.0` 新增：RFC 3339 以及 IANA/DST `zone_offset`/`format_rfc3339_zone`（TZif v1–v4、`VIS_TZDIR`/`TZDIR`）；`v0.15.0` 新增：7 个一等类型 `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime` + 63 个函数，DST gap/fold `reject\|earlier\|later\|compatible`，原生目标内置 33 个时区的 tzdb 回退（WASM 不内置），method sugar `d.format()`/`i.epoch_ms()` 等 |
| `std/crypto` | SHA-256/512，HMAC-SHA256/512，`ct_eq`，hex，`random_bytes`/`random_token`/`uuid_v4`（CSPRNG：Unix `/dev/urandom`，Windows `ring`；WASI 以 `VS0604` 拒绝）；`v0.13.0` 新增：`blake3`/`blake3_bytes`、`blake3_keyed`/`blake3_keyed_bytes`（32 字节 hex，纯 Rust，32 字节密钥；尚未支持 derive/XOF/SIMD） |
| `std/hash` | CRC-32 IEEE |
| `std/net` | TCP connect/listen/read/write（受 cap 约束）；`v0.13.0` 新增：UDP `udp_bind`/`udp_local_addr`/`udp_send_to`/`udp_recv_from`/`udp_close` 与 DNS `resolve`（句柄 `U<n>`，`cap[Net]`，max_bytes 1..=65507，timeout 0 表示阻塞，非 UTF-8 ⇒ `Err`） |
| `std/http` | HTTP/1.1 keep-alive + HTTP/2 客户端，TLS，`gzip`；`request/get_json/...`；服务端 `serve`/`serve_once`/`resp`/`resp_bytes`/`sse`/`json`；`parse_multipart`、`get_bytes`/`get_bytes_timeout`（自 `v0.16.0`）、`request_bytes`/`request_bytes_timeout`（自 `v0.17.0`）、`get_resp_bytes`/`get_resp_bytes_timeout`（自 `v0.19.0`） |
| `std/sqlite` | 参数化查询，`row_maps`/`row_map`/`as_*`，`transaction` |
| `std/math` | f64/i64，`gcd/lcm/is_prime`，`signum`/`clamp_int`/`min_int`/`max_int`，三角/双曲函数 |
| `std/base64` | 标准 + URL-safe；`encode_bytes`/`decode_bytes`；`encode_url_bytes`/`decode_url_bytes`（自 `v0.19.0`）；`encode_url_str`/`decode_url_str`（自 `v0.25.0`） |
| `std/env` | `get`/`has`/`vars`/`os`/`arch`/`home_dir`/`temp_dir`/`get_or`/`require`/`parse` |
| `std/io` | `eprint`/`eprintln`/`is_tty`/`read_stdin` |
| `std/rand` | 带种子的 PRNG（确定性，非 CSPRNG）：`int`/`float`/`bool`/`bytes`/`uuid`/`choice`/`shuffle` |
| `std/url` | `encode`/`decode`/`parse`/`parse_query`/`build_query`/`join` |
| `std/csv` | RFC 4180 parse/encode，`column`/`records`/`encode_records`，自定义分隔符，`stream` |
| `std/regex` | `is_match`/`find`/`replace_*`/`split`/`captures`/`captures_all`/`escape`（`regex-lite`） |
| `std/proc` | `run`/`run_with`/`run_out`/`run_with_out`（`ProcOut`），`spawn`/`spawn_with`（timeout/idle/stderr/process-group），`pid`/`exit` |
| `std/bytes` | 真实 `bytes` 类型：`len/slice/concat/from_*`/`to_str`/`hex`/`list`，endian `read/write_u16/32/64_le/be`，`get`，`split`/`replace`（自 `v0.23.0`），`join`/`split_once`/`rsplit_once`（自 `v0.24.0`），`rsplit`/`replace_first`/`replace_last`（自 `v0.25.0`），`trim`/`trim_start`/`trim_end`（自 `v0.26.0`），`last_index_of`/`contains`/`count`（自 `v0.27.0`），`trim_matches`/`trim_start_matches`/`trim_end_matches`（自 `v0.28.0`），`trim_ascii`/`trim_ascii_start`/`trim_ascii_end`（自 `v0.29.0`），`splitn`/`replace_n`（自 `v0.30.0`），`eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`（自 `v0.31.0`），`starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`（自 `v0.32.0`），`find_ignore_ascii_case`/`contains_ignore_ascii_case`（自 `v0.33.0`）、`count_ignore_ascii_case`（自 `v0.34.0`）、`rsplitn`（自 `v0.35.0`）、`split_inclusive`（自 `v0.36.0`）、`split_terminator`（自 `v0.37.0`）、`is_ascii`/`is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace`（自 `v0.38.0`）、`is_ascii_hexdigit`/`is_ascii_lowercase`/`is_ascii_uppercase`/`is_ascii_control`/`is_ascii_graphic`/`is_ascii_punctuation`（自 `v0.39.0`）、`is_empty`/`repeat`/`reverse`（自 `v0.40.0`）、`remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`（自 `v0.41.0`）、`chunks`/`windows`（自 `v0.42.0`）、`chunks_exact`/`rchunks`（自 `v0.43.0`） |
| `std/toml` | 子集 decode/encode（表、dotted key、数组表、inline table）；`v0.13.0` 新增：RFC 3339 offset date-time 规范化字符串 decode/encode；`v0.15.0` 新增：local date/time/local date-time 规范化字符串 decode/encode（`1979-05-27`、`07:32:00`、`1979-05-27T07:32:00.123`） |
| `std/args` | 将 CLI spec `long|short:kind=default` 解析为 `Json`，支持 `--`/`--k=v`/短标志组合 |
| `std/log` | `debug/info/warn/error/with_fields`，按 `VIS_LOG_LEVEL` 过滤，`VIS_LOG_FORMAT=text|json` |
| `std/ini` | 扁平 INI `section.key` 的 parse/encode，注释支持 `;`/`#` |
| `std/semver` | `is_valid`/`compare`（SemVer 2.0.0，忽略 build metadata） |
| `std/bit` | `band`/`bor`/`bxor`/`bnot`/`shl`/`shr`/`ushr` |
| `std/term` | `supports_color`/`paint`/`table`/`width` |
| `std/text` | `v0.13.0` 新增：`normalize`（NFC/NFD/NFKC/NFKD）、近似 `casefold`、近似 UAX #29 `graphemes`、`word_count` |
| `std/compress` | `v0.13.0` 新增：`bytes` 上的 gzip/zlib（`gzip_encode`/`gzip_decode`/`zlib_encode`/`zlib_decode`；`MultiGzDecoder`，64 MiB 上限）。`v0.20.0` 新增：原始 DEFLATE RFC 1951（`deflate_encode`/`deflate_decode`，64 MiB 上限）。`v0.21.0` 新增：`gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level`（级别 0..=9，越界 ⇒ `Err`） |
| `std/coll` | `v0.13.0` 新增：`sorted_insert`/`sorted_remove`/`merge_sorted`（`Result[list[T], Error]`，未排序/`NaN` 报错）、`rotate_left`/`rotate_right`（`list[T]`） |
| `std/testing` | `v0.13.0` 新增：`assert_eq`/`assert_ne`/`assert_true`/`assert_false`/`assert_ok`/`assert_err`（`Result[(), Error]`，不会 panic） |
| `std/shell` | `v0.13.0` 新增：纯 POSIX/Windows argv quote/join/split（`Result[..., Error]`，NUL ⇒ `Err`，不做展开，非 `cmd.exe` 转义） |

> 版本说明：**`v0.91.0`**（2026-12-30）是**大型功能版本**：`std/decimal`（16 个精确小数函数，`Decimal { mantissa, scale }`、`scale 0..=18`、规范化、远离零半舍入，非法数据/溢出/除零返回 `Err`）、二进制 HTTP multipart `http.parse_multipart_bytes`/`http.multipart_encode`（`MultipartPart`，保留原始字节）、跟随重定向的 GET bytes `http.get_resp_bytes_redirect`/`http.get_resp_bytes_redirect_timeout`（最多 5 次，返回含 4xx/5xx/304 的最终响应，2xx 解压 gzip，同步 H1/H2 + 异步）、循环标签 `ten: for/while/loop` + `break ten`/`continue ten`（静态标签检查，interpreter ≡ VM，保留 `defer`/`scope`）。**API-STD = 685/36**（`685 = 286 Result + 70 Option + 329 无通道`）；`API-CODES = 59`、`VBC1 = 2`、ABI v3、lock v4、`Value` 32B、0 `unsafe`、无新增 Cargo 依赖、无 `vis migrate`；仅打 `v0.91.0`，不打 `1.0.0`；详见 [`docs/vi/nang-cap-0.90-tinh-nang-0.91.md`](docs/vi/nang-cap-0.90-tinh-nang-0.91.md)。

> 版本说明（上一版本）：**`v0.90.0`**（2026-12-26）是**架构与性能（扩展 `bytes` 比较/affix 与 ASCII 大小写快速路径）**版本（**无 API/ABI/format 变更**、无 `vis migrate`、仅打 `v0.90.0` 标签、不打 `1.0.0`）：`bytes_contains_nhanh` 新增 `eq_ignore_ascii_case`/`strip_prefix`/`strip_suffix`/`remove_prefix`/`remove_suffix`，`coll_nhanh` 新增 `bytes.to_ascii_lowercase`/`to_ascii_uppercase` — 参数只求值一次，与 stdlib 语义一致，消除两次 R5c `format!` + `Vec` 参数 + 分派；VM 不变。发布二进制 A/B（`taskset -c 3`、21 组、`--interp --time --no-cache --unlimited-budget`）：bytesaffix 293→148 ms (−49.49%, 145 ms), strreplace −3.57% (2 ms), collops +4.55% (3 ms), strmisc +2.11% (2 ms), strsplit −1.68% (3 ms), strlookup +1.35% (3 ms), listmap +1.17% (2 ms), bytesidx +0.89% (1 ms), bytesops 0.00%, strparse −1.32% (2 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts 0.00%, strends −1.82% (1 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 −1.11% (4 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +2.99% (2 ms), opt-bench −4.17% (1 ms), mapbench 0.00%，stdout 一致。不变量：`API-STD 665/35`、`API-CODES = 59`、`VBC1 = 2`、`VIS_PLUGIN_ABI_V3 = 3`、`vis.lock` v4、`Value` 32B、0 `unsafe`、ADR-043 例外、固定 `rusqlite =0.37.0`；历史 `v0.89.0 = 665/35`、`v0.88.0 = 665/35`；缓存标签 `0.90.0+v090-2026-12-26-0.90-bytes-affix-case-fast-path`；非目标：无新 API、无语义变更，未运行 soak 24h。详见 [`docs/vi/nang-cap-0.89-baffix-0.90.md`](docs/vi/nang-cap-0.89-baffix-0.90.md)。

---

## 6. 延伸阅读与文档

- [`CHEAT-SHEET-ViScript.md`](CHEAT-SHEET-ViScript.md)——ViScript ↔ Python ↔ Rust ↔ TS/JS 详细速查表。
- [`web/server/static/content/examples/`](web/server/static/content/examples/)——可直接运行的示例：`xin-chao.vis`、`var-vong-lap.vis`（var/range）、`ham.vis`、`danh-sach.vis`、`danh-sach-nang-cao.vis`（min_by/max_by/count/remove_at）、`don-vi.vis`、`test.vis`、`bao-cao-lop.vis`、`cli-chao.vis`、`csv-join.vis`、`args-log.vis`（args+log+env）、`toml-config.vis`（TOML+merge_patch）、`tsv-report.vis`（CSV delimiter TSV）、`etl-sqlite.vis`（CSV→SQLite）、`log-analyzer.vis`（regex captures）、`version-gate.vis`（SemVer gate）、`bao-cao-so.vis`（group_by + math）、`json-cau-hinh.vis`（fs/JSON）、`chuoi-unicode.vis`（scalar Unicode）、`tong-hop.vis`（reduce + sort_desc + map.invert）、`ten-tieng-viet.vis`（越南语带声调命名）、`ban-ghi-with.vis`（type + with）、`enum-match.vis`（enum/match）、`ket-qua-result.vis`（Result + ?）、`closure-ham-bac-cao.vis`（closure/set）、`bat-dong-bo-async.vis`（async/await + spawn）、`trait-impl.vis`（trait/impl）、`dyn-trait.vis`（dyn Trait）、`kenh-chan.vis`（chan）、`duong-dan.vis`（path）、`chuoi-bao-cao.vis`（str）、`json-sua.vis`（JSON patch）、`csv-tong-hop.vis`（CSV）、`url-truy-van.vis`（URL）、`thoi-gian.vis`（time）、`bytes-bam.vis`（bytes/SHA-256/base64）、`thong-ke.vis`（list/map）、`mang-echo.vis`（net loopback）、`tep-walk.vis`（fs walk/glob）、`don-thu-muc.vis`（fs remove_dir/remove_all）、`http-get.vis`（http client + mock）、`sqlite-giao-dich.vis`（transaction + NULL）。按任务分类的目录见 [`web/server/static/content/examples/README.md`](web/server/static/content/examples/README.md)。
- [`docs/VISUP.md`](docs/VISUP.md)——`visup` 的完整安装、版本切换、签名校验与离线使用说明。
- [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md)——ViScript（interp/VM）与 Python 3、Rust 在 12 个微基准上的对比结果及复现方法。
- [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md)——`v0.91.0` 公开稳定契约（2026-12-30 发布；SemVer `0.x`）。
- [`docs/vi/nang-cap-0.16-len-0.17.md`](docs/vi/nang-cap-0.16-len-0.17.md) —— 0.16 → 0.17.0 升级指南（上一版，2026-12-25；越南语；`http.request_bytes`/`http.request_bytes_timeout` sync H1/H2 + async reactor、`{status, headers, body: bytes}` map、`599/35`（历史）；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.90-tinh-nang-0.91.md`](docs/vi/nang-cap-0.90-tinh-nang-0.91.md)——0.90 → 0.91.0 升级指南（2026-12-30，已发布；`std/decimal`、二进制 multipart、跟随重定向 GET bytes、循环标签；`API-STD 685/36`；增量、无破坏性变更）。
- [`docs/vi/nang-cap-0.89-baffix-0.90.md`](docs/vi/nang-cap-0.89-baffix-0.90.md) —— 0.89 → 0.90.0 升级指南（2026-12-26；已发布；扩展 `bytes` 的 `eq_ignore_ascii_case`/`strip_*`/`remove_*`/`to_ascii_*` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.88-replace-0.89.md`](docs/vi/nang-cap-0.88-replace-0.89.md) —— 0.88 → 0.89.0 升级指南（2026-12-26；上一版；双参数 `str.replace`/`replace_first`/`replace_last` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.87-coll-0.88.md`](docs/vi/nang-cap-0.87-coll-0.88.md) —— 0.87 → 0.88.0 升级指南（2026-12-26；上一版；无参数 `map.keys`/`values`、`list.reverse`、`bytes.hex`/`list`/`reverse` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.86-misc-0.87.md`](docs/vi/nang-cap-0.86-misc-0.87.md) —— 0.86 → 0.87.0 升级指南（2026-12-26；上一版；整合 `str` 快速路径并新增 `split`/`trim_matches`/`lines`/`split_whitespace`，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.85-split-0.86.md`](docs/vi/nang-cap-0.85-split-0.86.md) —— 0.85 → 0.86.0 升级指南（2026-12-26；上一版；扩展 `str` 的 `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.84-str-0.85.md`](docs/vi/nang-cap-0.84-str-0.85.md) —— 0.84 → 0.85.0 升级指南（2026-12-26；上一版；扩展单参数 `str` 的 `find`/`rfind`/`count`/`strip_prefix`/`strip_suffix` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.83-lookup-0.84.md`](docs/vi/nang-cap-0.83-lookup-0.84.md) —— 0.83 → 0.84.0 升级指南（2026-12-26；上一版；单参数 `list`/`map`/`bytes` 查询快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.82-bidx-0.83.md`](docs/vi/nang-cap-0.82-bidx-0.83.md) —— 0.82 → 0.83.0 升级指南（2026-12-26；上一版；扩展 `bytes.index_of`/`count` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.81-bytes-0.82.md`](docs/vi/nang-cap-0.81-bytes-0.82.md) —— 0.81 → 0.82.0 升级指南（2026-12-26；上一版；单参数 `bytes` 谓词族快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.80-parse-0.81.md`](docs/vi/nang-cap-0.80-parse-0.81.md) —— 0.80 → 0.81.0 升级指南（2026-12-26；上一版；无参数 `str.parse_int`/`str.parse_float`/`str.parse_bool` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.79-meta-0.80.md`](docs/vi/nang-cap-0.79-meta-0.80.md) —— 0.79 → 0.80.0 升级指南（2026-12-26；上一版；无参数 `str.byte_len`/`str.char_count`/`str.reverse` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.78-upper-0.79.md`](docs/vi/nang-cap-0.78-upper-0.79.md) —— 0.78 → 0.79.0 升级指南（2026-12-26；上一版；无参数 `str.upper`/`str.lower` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.77-trim-0.78.md`](docs/vi/nang-cap-0.77-trim-0.78.md) —— 0.77 → 0.78.0 升级指南（2026-12-26；上一版；无参数 `str.trim`/`trim_start`/`trim_end` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.76-pred-0.77.md`](docs/vi/nang-cap-0.76-pred-0.77.md) —— 0.76 → 0.77.0 升级指南（2026-12-26；上一版；无参数 `str` 谓词族快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.75-isascii-0.76.md`](docs/vi/nang-cap-0.75-isascii-0.76.md) —— 0.75 → 0.76.0 升级指南（2026-12-26；上一版；无参数 `str.is_ascii()` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.74-prefix-0.75.md`](docs/vi/nang-cap-0.74-prefix-0.75.md) —— 0.74 → 0.75.0 升级指南（2026-12-26；上一版；单参数 `str.starts_with`/`ends_with` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.73-contains-0.74.md`](docs/vi/nang-cap-0.73-contains-0.74.md) —— 0.73 → 0.74.0 升级指南（2026-12-26；上一版；单参数 `str.contains(sub)` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.72-std-lookup-0.73.md`](docs/vi/nang-cap-0.72-std-lookup-0.73.md) —— 0.72 → 0.73.0 升级指南（2026-12-26；上一版；通过 `StdId::from_name` 实现 `sig_of(std/*)` O(1) 查找，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.71-set-add-0.72.md`](docs/vi/nang-cap-0.71-set-add-0.72.md) —— 0.71 → 0.72.0 升级指南（2026-12-26；上一版；单参数 `set.add(v)`/`set.remove(v)` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.70-push-0.71.md`](docs/vi/nang-cap-0.70-push-0.71.md) —— 0.70 → 0.71.0 升级指南（2026-12-26；上一版；单参数 `list.push(v)` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.69-pool-0.70.md`](docs/vi/nang-cap-0.69-pool-0.70.md) —— 0.69 → 0.70.0 升级指南（2026-12-26；上一版；`call_hfn_than` 临时 `Vec` 池，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.68-set-0.69.md`](docs/vi/nang-cap-0.68-set-0.69.md) —— 0.68 → 0.69.0 升级指南（2026-12-26；上一版；单参数 `set.union/intersect/diff` 快速路径 + `set` helper 合并，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.67-len-0.68.md`](docs/vi/nang-cap-0.67-len-0.68.md) —— 0.67 → 0.68.0 升级指南（2026-12-26；上一版；单参数 `set.has(k)` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.66-len-0.67.md`](docs/vi/nang-cap-0.66-len-0.67.md) —— 0.66 → 0.67.0 升级指南（2026-12-26；上一版；无参 `.is_empty()` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.65-len-0.66.md`](docs/vi/nang-cap-0.65-len-0.66.md) —— 0.65 → 0.66.0 升级指南（2026-12-26；上一版；ASCII 字符串 `.len()` 加速，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.64-len-0.65.md`](docs/vi/nang-cap-0.64-len-0.65.md) —— 0.64 → 0.65.0 升级指南（2026-12-26；上一版；单参数 `map.get`/`has` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.63-len-0.64.md`](docs/vi/nang-cap-0.63-len-0.64.md) —— 0.63 → 0.64.0 升级指南（2026-12-26；上一版；无参 `.len()` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.62-len-0.63.md`](docs/vi/nang-cap-0.62-len-0.63.md) —— 0.62 → 0.63.0 升级指南（2026-12-26；上一版；简单变量复合赋值 `x += rhs` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.61-len-0.62.md`](docs/vi/nang-cap-0.61-len-0.62.md) —— 0.61 → 0.62.0 升级指南（2026-12-26；上一版；十进制整数字面量快速路径 + 无 `_` 浮点数免临时分配，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.60-len-0.61.md`](docs/vi/nang-cap-0.60-len-0.61.md) —— 0.60 → 0.61.0 升级指南（2026-12-26；上一版；`xs[i]=v` 直接写 env 槽，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.59-len-0.60.md`](docs/vi/nang-cap-0.59-len-0.60.md) —— 0.59 → 0.60.0 升级指南（2026-12-26；上一版；`HExpr::Interp` O(1) 容量估算，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.58-len-0.59.md`](docs/vi/nang-cap-0.58-len-0.59.md) —— 0.58 → 0.59.0 升级指南（2026-12-26；上一版；`int` 比较 + `%` 快速路径，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.57-len-0.58.md`](docs/vi/nang-cap-0.57-len-0.58.md) —— 0.57 → 0.58.0 升级指南（2026-12-26；上一版；`HExpr::Interp` 预分配，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.56-len-0.57.md`](docs/vi/nang-cap-0.56-len-0.57.md) —— 0.56 → 0.57.0 升级指南（2026-12-26；上一版；`worker_tick` inline guard + `worker_tick_cham`，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.55-len-0.56.md`](docs/vi/nang-cap-0.55-len-0.56.md) —— 0.55 → 0.56.0 升级指南（2026-12-26；上一版；将 `charge` 拆为 inline fast-path + `charge_cham`，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.54-len-0.55.md`](docs/vi/nang-cap-0.54-len-0.55.md) —— 0.54 → 0.55.0 升级指南（2026-12-26；上一版；预算关闭时跳过 `charge`，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.53-len-0.54.md`](docs/vi/nang-cap-0.53-len-0.54.md) —— 0.53 → 0.54.0 升级指南（2026-12-26；上一版；`x = x + rhs` fast-path，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.52-len-0.53.md`](docs/vi/nang-cap-0.52-len-0.53.md) —— 0.52 → 0.53.0 升级指南（2026-12-26；上一版；架构与性能（assign-var fast-path + inline value-ops），`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.51-len-0.52.md`](docs/vi/nang-cap-0.51-len-0.52.md) —— 0.51 → 0.52.0 升级指南（2026-12-26；上一版；架构与性能（`HExpr::Bin` 的 `int op int` fast-path），`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.50-len-0.51.md`](docs/vi/nang-cap-0.50-len-0.51.md) —— 0.50 → 0.51.0 升级指南（2026-12-26；上一版；架构与性能（`assign_depth` fast-path），`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.49-len-0.50.md`](docs/vi/nang-cap-0.49-len-0.50.md) —— 0.49 → 0.50.0 升级指南（2026-12-26；上一版；架构与性能（interpreter 内部符号表 FNV 哈希），`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.48-len-0.49.md`](docs/vi/nang-cap-0.48-len-0.49.md) —— 0.48 → 0.49.0 升级指南（2026-12-26；上一版；架构与性能（interpreter 热路径），`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.47-len-0.48.md`](docs/vi/nang-cap-0.47-len-0.48.md) —— 0.47 → 0.48.0 升级指南（2026-12-26；上一版；架构与性能（禁用预算 fast-path），`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.46-len-0.47.md`](docs/vi/nang-cap-0.46-len-0.47.md) —— 0.46 → 0.47.0 升级指南（2026-12-26；上一版；架构与性能（interpreter `EnvMap` FNV 哈希），`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.45-len-0.46.md`](docs/vi/nang-cap-0.45-len-0.46.md) —— 0.45 → 0.46.0 升级指南（2026-12-26；上一版；架构与性能（`Show`/JSON 格式化）无临时分配，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.44-len-0.45.md`](docs/vi/nang-cap-0.44-len-0.45.md) —— 0.44 → 0.45.0 升级指南（2026-12-26；上一版；架构与性能（字符串插值）`show_into`，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.43-len-0.44.md`](docs/vi/nang-cap-0.43-len-0.44.md) —— 0.43 → 0.44.0 升级指南（2026-12-26；上一版；架构与性能 `stream_pull` 重构，`API-STD 665/35` 不变；无兼容性破坏）。
- [`docs/vi/nang-cap-0.42-len-0.43.md`](docs/vi/nang-cap-0.42-len-0.43.md) —— 0.42 → 0.43.0 升级指南（2026-12-26；上一版；`bytes.chunks_exact`/`bytes.rchunks`、`API-STD 665/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.41-len-0.42.md`](docs/vi/nang-cap-0.41-len-0.42.md) —— 0.41 → 0.42.0 升级指南（2026-12-26；上一版；`bytes.chunks`/`bytes.windows`、`API-STD 663/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.40-len-0.41.md`](docs/vi/nang-cap-0.40-len-0.41.md) —— 0.40 → 0.41.0 升级指南（2026-12-26；上一版；`bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` 二进制、`API-STD 661/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.39-len-0.40.md`](docs/vi/nang-cap-0.39-len-0.40.md) —— 0.39 → 0.40.0 升级指南（上一版，2026-12-26；`bytes.is_empty`/`repeat`/`reverse` 二进制、`API-STD 657/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.38-len-0.39.md`](docs/vi/nang-cap-0.38-len-0.39.md) —— 0.38 → 0.39.0 升级指南（上一版，2026-12-25；`bytes.is_ascii_*` ASCII 分类二进制、`API-STD 654/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.37-len-0.38.md`](docs/vi/nang-cap-0.37-len-0.38.md) —— 0.37 → 0.38.0 升级指南（上一版，2026-12-25；`bytes.is_ascii*` 二进制、`API-STD 648/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.36-len-0.37.md`](docs/vi/nang-cap-0.36-len-0.37.md) —— 0.36 → 0.37.0 升级指南（上一版，2026-12-25；`bytes.split_terminator` 二进制、`API-STD 643/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.35-len-0.36.md`](docs/vi/nang-cap-0.35-len-0.36.md) —— 0.35 → 0.36.0 升级指南（上一版，2026-12-25；`bytes.split_inclusive` 二进制、`API-STD 642/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.34-len-0.35.md`](docs/vi/nang-cap-0.34-len-0.35.md) —— 0.34 → 0.35.0 升级指南（上一版，2026-12-25；`bytes.rsplitn` 二进制、`API-STD 641/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.33-len-0.34.md`](docs/vi/nang-cap-0.33-len-0.34.md) —— 0.33 → 0.34.0 升级指南（上一版，2026-12-25；`bytes.count_ignore_ascii_case` 二进制、`API-STD 640/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.32-len-0.33.md`](docs/vi/nang-cap-0.32-len-0.33.md) —— 0.32 → 0.33.0 升级指南（上一版，2026-12-25；`bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case` 二进制、`API-STD 639/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.31-len-0.32.md`](docs/vi/nang-cap-0.31-len-0.32.md) —— 0.31 → 0.32.0 升级指南（上一版，2026-12-25；`bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` 二进制、`API-STD 637/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.30-len-0.31.md`](docs/vi/nang-cap-0.30-len-0.31.md) —— 0.30 → 0.31.0 升级指南（上一版，2026-12-25；`bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` 二进制、`API-STD 635/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.29-len-0.30.md`](docs/vi/nang-cap-0.29-len-0.30.md) —— 0.29 → 0.30.0 升级指南（上一版，2026-12-25；`bytes.splitn`/`bytes.replace_n` 二进制、`API-STD 632/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.28-len-0.29.md`](docs/vi/nang-cap-0.28-len-0.29.md) —— 0.28 → 0.29.0 升级指南（上一版，2026-12-25；`bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end` 二进制、`API-STD 630/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.27-len-0.28.md`](docs/vi/nang-cap-0.27-len-0.28.md) —— 0.27 → 0.28.0 升级指南（上一版、2026-12-25；`bytes.trim_matches`/`trim_start_matches`/`trim_end_matches` 二进制、`API-STD 627/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.26-len-0.27.md`](docs/vi/nang-cap-0.26-len-0.27.md) —— 0.26 → 0.27.0 升级指南（上一版、2026-12-25；`bytes.last_index_of`/`contains`/`count` 二进制、`API-STD 624/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.25-len-0.26.md`](docs/vi/nang-cap-0.25-len-0.26.md) —— 0.25 → 0.26.0 升级指南（上一版、2026-12-25；`bytes.trim`/`trim_start`/`trim_end` 二进制、`API-STD 621/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.24-len-0.25.md`](docs/vi/nang-cap-0.24-len-0.25.md) —— 0.24 → 0.25.0 升级指南（上一版、2026-12-25；`bytes.rsplit`/`replace_first`/`replace_last` 二进制、`API-STD 618/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.23-len-0.24.md`](docs/vi/nang-cap-0.23-len-0.24.md) —— 0.23 → 0.24.0 升级指南（上一版，2026-12-25；`bytes.join`/`split_once`/`rsplit_once` 二进制、`API-STD 615/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.22-len-0.23.md`](docs/vi/nang-cap-0.22-len-0.23.md) —— 0.22 → 0.23.0 升级指南（上一版，2026-12-25；`bytes.split`/`bytes.replace` 二进制、`API-STD 612/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.21-len-0.22.md`](docs/vi/nang-cap-0.21-len-0.22.md) —— 0.21 → 0.22.0 升级指南（上一版，2026-12-25；`base64.encode_url_str`/`decode_url_str` 面向 `str` 的 URL-safe 无填充、严格 UTF-8、`API-STD 610/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.20-len-0.21.md`](docs/vi/nang-cap-0.20-len-0.21.md) —— 0.20 → 0.21.0 升级指南（上一版，2026-12-25；`compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` 级别 0..=9、`API-STD 608/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.19-len-0.20.md`](docs/vi/nang-cap-0.19-len-0.20.md) —— 0.19 → 0.20.0 升级指南（上一版，2026-12-25；`compress.deflate_encode`/`deflate_decode` 原始 DEFLATE RFC 1951、`API-STD 605/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.18-len-0.19.md`](docs/vi/nang-cap-0.18-len-0.19.md) —— 0.18 → 0.19.0 升级指南（上一版，2026-12-25；`base64.encode_url_bytes`/`decode_url_bytes`、base64/hex 编码优化、`API-STD 603/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.17-len-0.18.md`](docs/vi/nang-cap-0.17-len-0.18.md) —— 0.17 → 0.18.0 升级指南（上一版，2026-12-25；越南语；`http.get_resp_bytes`/`get_resp_bytes_timeout` 二进制 GET status+headers+body、`base64` 解码 −76%、`601/35`；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.15-len-0.16.md`](docs/vi/nang-cap-0.15-len-0.16.md) —— 上一版升级指南 0.15 → 0.16.0（2026-12-25；`http.get_bytes*` sync+async、`http.parse_multipart`（`filename*`/obs-fold/CTL）、json/toml/stream 优化、INI 修复、lint `--fix` L003、冻结常量检查、fuzz/soak；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.14-len-0.15.md`](docs/vi/nang-cap-0.14-len-0.15.md) —— 上一版升级指南 0.14 → 0.15.0（2026-12-21；`select:`、`Error.kind`/`code`、26 个 `std/sync` 函数、HTTP SSE/drain、信号/取消、插件 stress、wasm；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.13-len-0.14.md`](docs/vi/nang-cap-0.13-len-0.14.md) —— 0.13 → 0.14.0 升级指南（2026-12-19 发布；越南语；7 个一等时间类型、63 个 `std/time` 函数、`v0.14.0: 565/34`、DST gap/fold、IANA tzdb + 33 时区内置回退、method sugar、TOML local date-time；增量版本，无兼容性破坏）。
- [`docs/vi/nang-cap-0.12-len-0.13.md`](docs/vi/nang-cap-0.12-len-0.13.md) —— 历史：0.12 → 0.13.0 升级指南（2026-12-19 发布；覆盖真实 `ref[T]`/`weak[T]`、`defer`、API-STD 502/34、`vis lint`、JUnit/SARIF/snapshot、REPL/LSP auto-import、插件 ABI v3、`cap[Env]`/`cap[Term]` 强制、`std/time` IANA/DST、惰性 stream adapter、`Default`/`Ord`/`Hash` derives、`vis run --profile`）。
- [`docs/SPEC.md`](docs/SPEC.md) 与 [`docs/SPEC-lex.md`](docs/SPEC-lex.md)——关于词法、语法、类型系统、权限与 CLI 的完整规范性定义。
- [`editors/vscode/README.md`](editors/vscode/README.md)——VS Code 扩展的安装与配置说明。

---

## 从源码构建

若希望直接从源码仓库构建（需要 **Rust `1.100.1`**——仓库已通过 [`rust-toolchain.toml`](rust-toolchain.toml) 固定工具链版本，可在 <a href="https://rustup.rs" target="_blank" rel="noopener noreferrer">rustup.rs</a> 安装）：

```sh
git clone https://github.com/vifast-oss/ViScript.git
cd ViScript
./vis run web/server/static/content/examples/xin-chao.vis
```

在 Windows 上，请在 **Git Bash** 或 **WSL** 中执行本节的 `sh` 命令（PowerShell 不能直接执行 `./` 形式的 sh 脚本）。

打包发行二进制（不包含内部测试二进制）：

```sh
./bin/vis-release
```

### 仓库结构与贡献

- `crates/`——主工作区中的 24 个 Rust crate（`0.91.0`，2026-12-30 发布），采用五层 DAG 架构，0 个 `unsafe`。
- `vis-host-wasm/`——WASI runner（`wasm32-wasip1`）的独立工作区。
- `bin/`——开发与发布工具（`vis`、`vis-dev`、`vis-release`、`vis-targets` 等）。
- `docs/`、`web/server/static/content/examples/`、`test/`、`editors/vscode/`——规范、示例、测试集与 VS Code 扩展。

提交 PR 前，请运行必需门禁 `./vis-dev gate --fast`，并阅读 [`CONTRIBUTING.md`](CONTRIBUTING.md) 与 [`AGENTS.md`](AGENTS.md)。README 中的 ViScript 代码块使用围栏 ```` ```python title="ViScript" ```` 以便 GitHub 临时提供语法高亮（参见 [`infra/linguist/`](infra/linguist/)），并由 `python3 test/readme-examples.py` 自动校验。

## 许可证

源码以双许可证 **MIT OR Apache-2.0** 发布。

[`resources/brand/`](resources/brand/) 中的 Logo、wordmark 与品牌资产**不**属于上述两种许可证的授权范围——详见 [`TRADEMARKS.md`](TRADEMARKS.md)。
