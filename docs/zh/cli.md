<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# `vis` 命令行工具手册

[Tiếng Việt](../vi/cli.md) | [English](../en/cli.md) | [日本語](../ja/cli.md) | **简体中文** | [한국어](../ko/cli.md)

本文档为 `vis` 命令行工具的实践性参考手册，面向日常开发、测试、打包与持续集成场景。关于项目结构（模块、测试/语义测试、包管理与 CI）的系统说明，请参阅[项目处理](../vi/xu-ly-du-an.md)；关于语言与工具链的规范性定义，请参阅 [`SPEC.md`](../SPEC.md) 第 9 节。本文档仅提供命令用法、示例与工程实践建议。

## 0. 快速入门

```sh
vis --version            # vis 0.22.0
vis run chao.vis         # 运行（默认使用 VM 与缓存）
vis check chao.vis       # 仅进行语法与类型检查
vis fmt --check chao.vis # CI：检查代码是否已符合格式规范
vis test                 # 运行最近的测试套件（默认 test/sem）；可用 --reporter tap|json|junit 选择格式
vis lint app.vis         # 静态 lint L001..L005（--json/--format sarif、--allow/--deny、--fix）
vis completion bash      # 输出 shell 补全脚本（bash|zsh|fish|powershell）
```

三项易混淆的约定：

- `vis <文件.vis|.vish|.visb>` 等价于 `vis run <文件…>`。
- `--` 之后的所有参数均视为**程序参数**，而非 `vis` 的选项。
- 示例采用 `sh` 语法；在 PowerShell 中，请将 `< 文件` 替换为 `Get-Content 文件 |`，将 `VAR=…` 替换为 `$env:VAR=…`，并将 `jq`/`sort` 替换为等价的 PowerShell 命令。

退出码约定：`0` 表示无诊断；`1` 表示存在诊断（`check`/编译器）、`main` 返回 `Result.Err`、测试失败或 `fmt --check` 发现需修正的格式；`2` 表示命令行用法错误（包括 `run` 遇到语法/类型错误；能力被拒绝 `VS0604` 亦返回 `2`）；`3` 表示无法强制启用内核沙箱；`4` 表示 `--sandbox-check` 无法读取 LSM 状态；`101` 表示运行时陷阱；`130` 表示在 REPL 中收到 Ctrl-C。原生 `vis run`（feature `http2`）收到 `SIGINT`/`SIGTERM` 时以 `130`/`143` 退出；若 `http.serve` 正在运行，第一次信号触发优雅排空后以 `0` 退出，第二次信号立即以 `130`/`143` 退出。

## 1. 运行程序

```sh
vis run app.vis
vis run app.vis -- --ten Minh --lan 3   # main(args) 接收 ["--ten","Minh","--lan","3"]
vis run --interp app.vis                # 使用 HIR 解释器引擎（用于对照/调试）
vis run --no-cache app.vis              # 使用 VM（默认），不读写缓存
vis run -e 'print("hi")'                # 内联代码，不使用缓存
vis run --stdin < app.vis               # 从 stdin 读取程序
vis run --time app.vis                  # 向 stderr 附加 "# time: …"
vis run --profile ho-so.json app.vis    # 运行时结束后写入单行 JSON 性能概要
```

- `--strict-caps` 默认启用；`--no-strict-caps` 可显式关闭（仅当程序使用 `use pkg/...` 时才会给出警告）。
- `--dry` 输出能力清单后退出；`--sandbox-check` 输出沙箱诊断信息。
- `--explain-perms` 输出运行时已授予/被阻止权限的说明。
- `--sqlite-debug` 输出 SQLite 版本横幅及 SQLite 原始消息（与 `--explain-perms` 功能不同）。
- `--tap` 为单次运行输出 TAP 13 格式结果。
- `VIS_WORKERS`/`--workers` 选择 worker 数量；`--max-budget` 设置运行步数预算（默认 **40,000,000**；超出阈值将触发 `VS0510`，退出码 101）；`--unlimited-budget` 关闭语义层面的步数限制。
- `VIS_SSRF_GUARD=1` 启用 SSRF/DNS pinning 防护：拒绝 loopback/private/link-local/unspecified/multicast/CGNAT/文档地址（包括 IPv4-mapped IPv6 `::ffff:127.0.0.1`），在 DNS 解析后只连接已批准的精确地址；默认关闭。
- `--dump-bytecode` 输出字节码；`--dump-deps` 输出依赖图。
- `--sandbox` 在沙箱中运行；`--audit-caps` 记录缺失能力的访问（包括 `cap[Env]`/`cap[Term]`）但不阻止。
- `--grant <名称>=<值>` **替换**已声明能力的根/允许列表（包括 `cap[Dir]`/`cap[Net]`/`cap[Proc]`/`cap[Env]`，例如 `--grant e=HOME`），不会新增权限；未声明的名称属于用法错误（退出码 2）。
- 自 `v0.14.0` 起强制实施 `cap[Env]`/`cap[Term]`（`ST-1387`）：`env.get/has/get_or/require` 需要匹配的 `cap[Env]`（裸写或 `@ "*"` 允许所有变量，多个 `@ "NAME"` 组成允许列表）；`env.vars` 按允许列表过滤；`std/term.*` 以及 `io.is_tty`/`io.read_line`/`io.read_stdin` 需要 `cap[Term]`；缺失时以 `VS0604` trap（消息只列出变量名）。`env.parse`、`io.eprint`/`eprintln`、`print`/stdout、`std/log` 不需要 `cap[Term]`。
- `--profile <文件>` / `--profile=<文件>`（`v0.14.0`，`ST-1390`）：运行时结束后写入**单行** JSON 概要，键序固定为 `schema_version`（= 1）、`engine`（`vm`/`interp`）、`steps`、`elapsed_us`、`exit_code`、`stdout_bytes`、`stderr_bytes`、`functions`（`{name, calls}` 数组，统计真实用户函数调用，按名称字节排序；去掉模块/类型前缀与 `$async` 后缀，闭包/lambda 记为 `<lambda>`）。可与 `--interp`/`--stdin`/`-e`/`--tap`/`--time`/`--sandbox` 同用；**不可**与 `--dry`/`--dump-bytecode`/`--dump-deps` 同用（退出码 2）。重复标志、空路径或缺值 ⇒ 退出码 2；运行时之前的错误（加载/解析/类型检查/codegen）不写文件；写文件失败 ⇒ stderr + 退出码 2；成功时不改变程序 stdout/stderr/退出码。自 `ST-1398` 起：会把 worker（`--workers > 1`）和 async 入口（`async fn main`）的调用计入 `functions`；不含调试器 DAP/覆盖率 lcov。

## 2. 运行前检查

```sh
vis check app.vis
vis check --syntax app.vis              # 仅进行词法/语法分析，跳过类型检查
vis check --no-extern app.vis           # 禁用外部程序调用
vis check --json app.vis                # 输出单个压缩 JSON 对象，便于 CI 处理
vis check --json --with-help app.vis    # 为全部 59 个代码附加 cause/fix
vis check --json --with-help --lang en app.vis  # 以英文输出 cause/fix
vis check --lang en app.vis                     # 以英文输出诊断消息
vis run --lang ja app.vis                       # 以日文输出静态诊断消息
vis check --fix app.vis                 # 应用机器可读的修复建议（suggestion）
vis fix app.vis                         # `check --fix` 的简写别名
vis check --fix --dry-run app.vis       # 仅列出建议；若仍有建议则退出码为 1
vis check --stdin < app.vis
vis check --format sarif app.vis           # SARIF 2.1.0 单行 JSON（同样支持 --stdin）
vis check --format json app.vis            # 等价于 --json（schema v2）
```

默认情况下，`vis check` 输出 TAP（`ok 1 - <文件>` / `not ok 1 - <文件>` + 诊断信息）。`--format text|json|sarif` 选择输出格式：`text` 为 TAP 13，`json` 等价于 `--json`（schema v2），`sarif` 输出供 CI/IDE 使用的 **SARIF 2.1.0 单行 JSON**（`runs[0].tool.driver.name = "vis"`，`rules` 带 `shortDescription`，`results` 带 `ruleId`/`level`/`message`/`locations`，存在 `suggestion` 时附 `fixes`）；适用于文件输入与 `--stdin`（虚拟文件 `-`），退出码和 `--lang` 行为与 TAP/`--json` 一致。支持 `--format=<值>`；非法值或重复 `--format`、`--json` 与 `--format text|sarif` 同用、非 JSON 模式使用 `--with-help`、以及 `--fix` 与 `--json`/`--format sarif` 同用均返回退出码 2（stdout 为空）。

`vis check --json`（schema v2）格式如下：

```json
{"schema_version":2,"ok":false,"files":[{"file":"app.vis","diagnostics":[
  {"code":"VS0412","line":3,"col":11,"severity":"error","message":"…",
   "suggestion":{"title":"Thay `contains` bằng `has`","replacement":"has",
                 "line":3,"col":13,"end_line":3,"end_col":21}}
]}]}
```

`diagnostics[]` 可选包含 `suggestion` 字段——即**机器可读**的修复建议：`title` 用于展示，`replacement` 用于替换区间 `[line:col, end_line:end_col)`（1-based，结束位置为**排他性**边界，与 LSP 一致）。不含建议的诊断**不出现**该字段（从而保持旧输出的字节级兼容）。

`--json --with-help` 会附加 `cause`/`fix` 字段——即“原因”与“修复方式”，覆盖**全部 59 个代码**（内容与 `vis explain --long` 一致）。`--lang vi|en|ja|zh|ko` 用于选择**诊断消息**（45 个结构化 `MsgId` 模板 + ST-1242 的 631 条 Tier-1 目录模板；在非越南语下尚无对应模板的变体将回退为该代码的短消息——细节有所损失，但 `vi` 保留原始消息）以及 `cause`/`fix`（覆盖全部 59 个代码、全部 5 种语言）的语言。优先级顺序为 **`--lang` > `VIS_LANG` > `vis.toml` 中的 `[diagnostics] lang` > `vi`**。默认 `vi` 保持**字节级不变**的原始输出；`VSxxxx` 代码本身不变。`vis run` 亦会读取脚本附近的 `[diagnostics] lang` 配置。未指定 `--with-help` 时，相关字段不出现，输出保持字节级不变：

```json
{"code":"VS0204","line":1,"col":9,"severity":"error","message":"…",
 "cause":"`const A = 1` thiếu kiểu; `const` không suy kiểu từ giá trị.",
 "fix":"Ghi kiểu tường minh: `const A: int = 1` (tương tự `str`, `bool`, `float`)."}
```

`vis check --fix` 将上述建议应用于**程序中的所有文件**（主文件以及通过 `use` 引入的模块）：对每个文件按偏移量排序，跳过重叠建议，写回后重新检查并输出剩余 TAP。除类型系统产生的替换建议外，`--fix` 还可在诊断 `VS0301` 报告模块尚未 `use` 时，于文件头部注释 `#`/`use` 块之后插入 `use std/<module>`。待修复文件必须处于 **NFC/LF** 形式（字节 span 指向已规范化文本；CRLF 或非 NFC 将导致退出码 2，且不执行修改）。`--dry-run` 不写入文件；若仍有建议则退出码为 1。`--fix` 不可与 `--json`/`--stdin`/`--format json|sarif` 同时使用。

可使用 `jq` 提取错误代码：

```sh
vis check --json app.vis | jq -r '.files[].diagnostics[].code' | sort -u
# 查看修复建议（若存在）
vis check --json app.vis | jq -r '.files[].diagnostics[] | select(.suggestion)
  | "\(.suggestion.line):\(.suggestion.col) \(.suggestion.title) → \(.suggestion.replacement)"'
```

## 2a. 静态 lint：`vis lint`

```sh
vis lint app.vis                     # text: 文件:行:列、级别、规则代码 + 消息
vis lint --json src/                 # 单个紧凑 JSON 对象（schema_version 1）
vis lint --format sarif src/         # 用于 CI 的 SARIF 2.1.0
vis lint --allow L004 app.vis        # 禁用规则（L00x 代码/规则名，或 `all`）
vis lint --deny unused-var app.vis   # 将规则提升为 error
vis lint --fix app.vis               # 应用安全修复（L001 unused-var → _名称，L003 单行 unused-import，L004 trailing-whitespace）
vis lint --lang en app.vis           # 输出英文规则消息
```

稳定规则：`L001 unused-var`（`let`/`var` 引入但未使用的绑定——**仅检查 `let`/`var`**，包括 `let` 中的解构；不检查函数/lambda 参数、`for` 循环变量、`match`/`if let` 模式；以 `_` 开头的名称忽略）、`L002 unreachable-code`（`return`/`break`/`continue`/`panic` 之后的语句，或始终退出的 `if`/`match` 分支之后的语句）、`L003 unused-import`（未使用的 `use`/`from ... use` 项；跳过 `pub use`/`pub(pkg) use`）、`L004 trailing-whitespace`（行尾空格/制表符——`L001` 建议改名为 `_名称`，`L004` 建议删除，`--fix` 同时修复两者）、`L005 must-use`（忽略纯调用/方法的返回值——直接取自类型检查器的 `VS0417` 诊断，不另做 must-use 分析）。存在语法/类型错误的文件以 `VSxxxx` 诊断报告（规则 `compile`、级别 `error`），且不运行 HIR 规则。

格式：text 为 `文件:行:列: 级别[代码 规则名]: 消息`（默认 `warning`，`--deny` 后为 `error`）；`--json`（= `--format json`）为单个紧凑 JSON 对象，含 `schema_version: 1`、`ok`、`files[].diagnostics[]`（`code`、`rule`、`severity`、`line`、`col`、`message`，存在时含 `fix`）；`--format sarif` 输出单行 SARIF 2.1.0（`vis-lint`）。`--allow <规则>`/`--deny <规则>` 接受 `L001`..`L005`、规则名或 `all`（可用逗号分隔），重复时后者生效。`--fix` 应用安全修复后重新 lint，并将修复数量输出到 stderr（不可与 `--json`/`--format json|sarif` 同用）。

目录递归遍历 `.vis`/`.vish` 文件（跳过隐藏目录、`vendor`、`target`、`node_modules`，不跟随符号链接）。在首个输入路径附近的 `vis.toml` 中可作最小配置：

```toml
[lint]
allow = ["L004"]
deny = ["unused-var"]
```

规则优先级：CLI 标志覆盖 `[lint]`；重复的 `--allow`/`--deny` 后者生效。`--lang` 选择消息语言（`--lang` > `VIS_LANG` > `[diagnostics] lang` > `vi`）；规则消息仅有越南语/英语（其他语言回退到越南语），编译器诊断支持全部 5 种语言。退出码：`0` 干净、`1` 有任何诊断（warning 或 error，包括文件的语法/类型错误）、`2` 命令行用法错误、未知规则、无法读取文件/`vis.toml`，或目录中没有 `.vis`/`.vish` 文件。

## 2b. 文件变更后自动重新执行：`vis watch`

```sh
vis watch check app.vis              # 文件修改后自动重新执行 vis check
vis watch test test/sem              # 监视整个目录，重新执行 vis test
vis watch run app.vis -- --ten Minh  # -- 之后的参数传递给程序
vis watch --poll 100 check app.vis   # 扫描周期 100 ms（最小值 50）
vis watch --once run app.vis         # CI：仅执行一次，返回 vis run 的退出码
```

Watcher 通过扫描元数据工作（不引入额外依赖），对连续变更进行去抖合并后再重新执行；watcher 自身的提示信息输出到 **stderr**，stdout 保留给子进程输出。`--once` 不进入循环，适用于 CI 或测试场景。可通过 Ctrl-C 停止。`test` 接受**目录**参数；`check`/`run` 要求**文件**参数（传入目录将返回退出码 2，并给出明确说明）。

## 2c. 单文件打包：`vis bundle`

多文件程序可被打包为**单个** `.visb` 文件，以便复制或发布：

```sh
vis bundle app.vis                      # → app.visb（默认同名）
vis bundle                              # 在含 vis.toml 的项目中：使用入口文件，生成 <name>.visb
vis bundle app.vis -o dist/app.visb     # 指定输出路径
vis bundle app.vis --force              # 覆盖已存在的包
vis run dist/app.visb -- --ten Minh     # 与源程序相同方式运行
vis bundle --verify dist/app.visb       # CI：校验 sha256/格式，不执行程序
vis bundle --list dist/app.visb         # 列出每个文件的 `<相对路径>\t<字节数>`
vis bundle app.vis --lang en            # 按指定语言输出加载/类型检查诊断
```

包中包含整个模块图的**源代码**（若使用 `use pkg/...`，则同时包含 `vis.toml` + `vis.lock` + `vendor/<name>@<ver>/…`；bundle v2，`VISB` 头部版本为 1，`kind=1`），打开时对整个数据块进行 `sha256` 校验。以下情况将被拒绝打包：程序仍存在错误；`-o` 与输入文件冲突；或路径不安全（绝对路径、`..`、重名、Windows 设备名等）。运行 `.visb` 时保留 `vis run` 的相关选项（`--interp`、`--workers`、`--dry`、`--tap`、`--max-budget` 等）、`--` 之后的参数、当前工作目录与 stdio；诊断信息以 `<包>!<相对路径>` 形式显示，而非临时路径。`.visb` 后缀对应 `VISB` v1 容器——当前 `kind = 1`（源码），`kind = 2` 预留给未来的字节码格式。打包阶段的诊断语言遵循 `--lang vi|en|ja|zh|ko` > `VIS_LANG` > `vis.toml` 中的 `[diagnostics] lang` > `vi`。

## 3. 运行测试

```sh
vis test                         # 最近的 test/sem
vis test test/std                # 指定目录
vis test --filter cong           # 仅运行名称中包含 "cong" 的用例
vis test --fail-fast             # 在首个失败用例后停止
vis test --list                  # 仅列出，不执行
vis test --json                  # 输出 TAP/JSON，便于 CI 处理
vis test --repeat 3 --shuffle --seed 7
vis test --shard 1/4             # 在 4 台机器间均分
vis test --jobs 4                # 并行执行
vis test --slowest 5             # 向 stderr 输出最慢的 5 个用例
vis test --json-out kq.json      # 将 JSON 诊断写入文件（stdout 仍为 TAP）
vis test --timeout 2000          # 每个用例 ≤ 2000 ms
vis test --reporter junit        # stdout 为 JUnit XML（一个 testsuite）
vis test --junit                 # --reporter junit 的别名
vis test --junit-out kq.xml      # 将 JUnit XML 写入文件（stdout 仍由所选 reporter/TAP 输出）
vis test --update-snapshots      # 更新/创建 .snap（别名 --snapshot-update；不可与 --list/--jobs > 1 同用）
```

- `vis test` **不接受** `--` 或程序参数；它执行测试，而非运行 `main`。
- Fixture 由 `<名称>.vis` + `.out` 组成，按字节比较 stdout（忽略 `.out` 首行 SPDX）；若存在 `<名称>.snap`，则按原始 stdout 逐字节精确比较（不忽略 SPDX，包含末尾换行）且 `.snap` 优先于 `.out`；`.err`/`.trap`/`.out_prefix` 保持原有行为，不使用 `.snap`。`.err` 要求以正确代码失败（`VS05xx` ⇒ 退出码 101，其余为 2）。
- `--update-snapshots`（别名 `--snapshot-update`）：仅在退出码匹配时用原始 stdout 覆盖已有 `.snap`，或为尚无 `.out/.snap/.err/.trap/.out_prefix` 的 fixture 创建新 `.snap`；拒绝符号链接/测试根目录外目标，原子写入，并向 stderr 输出 `# snapshots: đã ghi N tệp .snap`；不可与 `--list` 或 `--jobs > 1` 同用（退出码 2）。**限制：** stdout 在比较/写入前按 UTF-8 lossy 解码，非法 UTF-8 字节可能被替换——不要用 `.snap` 锁定二进制原始输出。
- **Fixture 钩子（`ST-1402`）**：在包含 `test fn` 的文件中，普通顶层函数 `fn before_each()`/`fn after_each()`（非 `async`、零参数）会按 `before_each` → 测试 → `after_each` 的顺序包围每个测试；钩子失败则该用例失败；`--filter`/`--list` 不执行钩子；不含 `test fn` 的 fixture 不受影响；`after_each` 以 `defer` 形式生成，因此测试主体发生 trap/`panic` 时仍会执行；`before_each` 中的 trap 仍会跳过 `after_each`。
- `--timeout <ms>` 同时适用于 `test fn` 与 fixture。
- `--filter <关键字>` 按 `test fn` 名称或显示路径筛选（不区分大小写；以空格分隔的多个词按 AND，每个词须匹配名称或路径）。
- `--interp` 选择 HIR 解释器引擎（VM 为默认；`--vm` 已移除）；`--strict-caps`/`--no-strict-caps` 的语义与 `vis run` 一致。
- `--json-out <文件>` 写入 **JSON**（而非 TAP）；若同时指定 `--json`，stdout 亦为 JSON。
- `--reporter tap|json|junit` 选择 stdout 格式（默认 `tap`）。`--reporter junit`（或别名 `--junit`）输出 **JUnit XML**：包含一个 `<testsuite name="viscript" tests="N" failures="F" errors="0" skipped="0" time="…">`，每个用例一个 `<testcase name="…" time="…">`（秒，保留 3 位小数），失败用例带 `<failure message="…">…</failure>`；退出码仍为 0/1/2。`--junit-out <文件>`/`--junit-out=<文件>` 将相同 XML 独立写入文件（默认 stdout 仍为 TAP，可与 `--reporter` 或 `--json-out` 组合）。重复/未知的 `--reporter`、`--junit` 与 `--json` 同用、`--reporter junit` 与 `--json` 同用、空/重复的 `--junit-out`、以及 `--junit`/`--junit-out` 与 `--list` 同用均为用法错误（退出码 2）。

## 3b. 性能测量：`vis bench`

```sh
vis bench                              # 项目/当前目录中的全部 bench fn
vis bench bench/so_sanh.vis            # 指定文件/目录
vis bench --filter map_build --json    # 按 bench 名称/路径过滤，输出机器可读结果
vis bench --warmup 2 --iters 1000 --samples 7
vis bench --json-out base.json && vis bench --compare base.json  # 比较 median_ns（差值输出到 stderr）
vis bench --compare base.json --threshold 10%  # CI 门禁：回归 >10% 或缺少基线 ⇒ exit 1
```

每个 `bench fn` 在独立子进程中以 `vis run --no-cache` 对原始源文件执行（从而保留 `use ./`、`../`、`vis.lock`、同包内的 `pub(pkg)` 以及 `[dev-dependencies]`），在 `W` 轮预热后围绕 `N` 轮循环使用 `time.monotonic_ns()` 进行计时。选项包括：`--interp`、`--strict-caps`/`--no-strict-caps`、`--cap <spec>`、`--filter <关键字>`（不区分大小写；以空格分隔的多个词按 AND 匹配 bench 名称/文件路径）、`--list`、`--json`、`--json-out <path>`、`--compare <baseline.json>`（在 stderr 输出 median_ns 差值，不改变 stdout/exit）、`--threshold <pct>`（需配合 `--compare`，接受 `10`/`10%`；median_ns 超出阈值、缺少基线或 bench 失败时在 stderr 输出汇总并 exit 1，stdout 不变）、`--warmup <N>`（默认 2）、`--iters <N>`（省略时自动校准至约 50 ms/样本）、`--samples <N>`（默认 5，范围 1..=10000）。stdout 表格格式为：`bench <名称> (<文件>): iters=<n> samples=<s> min=… median=… p95=… max=… mean=…`；退出码 `0` 表示成功，`1` 表示存在 bench 陷阱/错误，`2` 表示用法错误或未找到路径。

## 4. 代码格式化

```sh
vis fmt app.vis                  # 输出格式化后的版本
vis fmt --write app.vis          # 原地覆盖写入
vis fmt --check app.vis          # CI：0 表示已规范，1 表示需要修正，2 表示语法错误
vis fmt --check --stat src/      # 输出汇总统计
vis fmt --check --diff app.vis   # 查看 diff（--diff 仅可与 --check 同用）
vis fmt --check --json src/      # 机器可读输出：{ok, files:[…]}
vis fmt --check --list src/      # 仅列出需要修正的文件
vis fmt --indent-report src/     # 报告各文件的缩进情况
vis fmt --stdin --mode command < app.vish
vis fmt --check --normalize-use src/    # 规范化/合并 use/from/pub use（需显式启用）
vis fmt --line-width 80 --write src/    # 在逗号/管道处折行（需显式启用，幂等）
vis fmt --lang en app.vis               # 将语法错误诊断消息翻译为英文
```

默认行为包括：NFC 规范化、CRLF→LF、制表符→4 个空格、去除行尾空白、确保文件以单个换行符结尾。`--lang vi|en|ja|zh|ko`（或 `VIS_LANG`、`vis.toml` 中的 `[diagnostics] lang`）通过 `MsgId` 与带参数的目录模板翻译 `fmt` 错误中的语法诊断消息（包括文本、`--json` 与 `--stdin` 输出，ST-1294）；没有目录模板的词法诊断使用所选语言的短消息。优先级为 `--lang` > `VIS_LANG` > `vis.toml` > `vi`；默认 `vi` 保持字节级原始输出。`--normalize-space`（需显式启用）进一步规范化表达式空白；未指定时保持原样。`--normalize-use`（需显式启用）对 `use`/`from`/`pub use`/`pub from`/`pub(pkg) use`/`pub(pkg) from` 列表进行排序/去重与合并（保持可见性边界，保留内部含注释的节点，不跨越注释/空行合并）；`pub ( pkg )` 默认规范化为 `pub(pkg)`。`pub(test)` 已于 `v0.7.0` 移除（解析器报告 `VS0201`）。`--line-width <N>`（需显式启用，`ST-1405`，`N` 取 `20..=1000`）在括号内逗号后或 `|>`/`.`/`?.` 前折行，按块深度+括号深度缩进，不拆分 token/注释，无损且幂等；仅适用于脚本（`.vish` 不变；`--stdin --mode command` 同用退出码 2）。

## 5. 从 `##` 注释生成 API 文档

```sh
vis doc src/                    # 为整个目录生成 Markdown
vis doc src/ --format json      # 机器可读格式
vis doc src/ --format html      # 自包含 HTML 页面（可用浏览器打开）
vis doc src/ --format html --out site/   # 生成静态页面集：index.html + 各文件页面
vis doc --std                   # 查阅 502 个 std/<module> 函数（按模块分组）
vis doc --std --module http     # 仅查看单个模块（http、str、time 等）
vis doc --std --methods         # 列出 99 个核心方法（按接收者分组）
vis doc --std --methods --module list # 仅列出一个接收者分组（list、map、str、Error、* 等）
vis doc --std --search path.join  # 按名称或签名筛选（不区分大小写）
vis doc --std --lang en         # 输出 5 种语言的 md/html 标题（vi|en|ja|zh|ko）
vis doc --std --format html --out api/   # 生成静态 HTML API 页面，无需源代码
vis doc src/ --public-only      # 仅输出公开条目
vis doc src/ --lang en          # 按指定语言输出解析诊断
```

`##` 注释附着于文件级条目；`vis doc` 支持单文件与递归目录。`--format html` 会对 HTML 进行转义（`&lt;`、`&amp;` 等），提供带锚点的目录与内部 `use ./` 链接，并内联自包含 CSS——**不包含** JavaScript 或外部资源；`--public-only` 对三种格式均生效。`md`/`json` 输出保持字节级不变。`--out <目录>`（仅适用于 `html`）会生成 `index.html` 及每个文件对应的页面（`<slug>.html`），使用相对链接，重复执行时覆盖；单文件输入则生成 `index.html`。配合 `<path>` 使用时，`--search <关键字>` 筛选源文档条目（不区分大小写；以空格分隔的多个词按 AND 匹配路径、签名和 `##` 注释）；目录模式下丢弃没有匹配条目的文件。`--std --methods`（只能与 `--std` 一起使用）从 `builtin_method::METHODS` + `SHOW_UNIVERSAL` 输出 99 个核心方法（md/json/html；JSON 使用 `groups`/`group_count`；`--search` 支持 AND）。`--module <receiver>` 仅保留一个接收者分组（不区分大小写；`*` 为通用 `show` 分组；未知接收者 ⇒ 退出码 2）。`--std` 基于**单一 `FUNCS` 表**生成查阅页面（名称 + 签名，按 35 个模块分组；调用方式为 `use std/<module>` + `<module>.<fn>`），无需提供 `<path>`；`--module <名称>` 将结果限定为单个模块（未知名称 ⇒ 退出码 2）；`--search <关键字>` 按完整名称或签名进一步筛选（不区分大小写；以空格分隔的多个词为 AND），可与 `--module` 组合；无匹配 ⇒ `0` 个函数 / `0` 个模块（md/json/html 仍有效）；未带 `--std` 且未提供 `<path>`，或关键字为空 ⇒ 退出码 2；`md`/`json`/`html` 行为同上，`--out` 生成 `index.html`。`--std` 的 `md`/`html` 标题与标签遵循 `--lang` > `VIS_LANG` > `vi`（支持 5 种语言）；JSON 中立且 5 种语言完全一致。`vis doc` 的解析诊断语言遵循 `--lang` > `VIS_LANG` > `vis.toml` 中的 `[diagnostics] lang` > `vi`；源码文档的结构框架及 HTML 界面文字（如 `Mục lục`）仍保持越南语。

## 6. REPL

```sh
vis repl                    # 文本界面
vis repl --lang en          # 将 VSxxxx 诊断翻译为英文
vis repl --format viterm    # Viterm 界面
:type 1 + 2
:doc str.split             # 输出签名：str.split(str, str) -> list[str]
:doc map.entries           # 亦支持方法：map.entries(map[K, V]) -> list[tuple[K, V]]
:doc list.                 # 列出接收者 `list` 的所有成员（std/方法/会话）
:doc Diem.x                # 会话内 record 字段 / enum 变体（如 :doc Mau.Do）
:env                       # 列出会话中的名称及其静态类型
:load vd.vis               # 将整个文件作为原子块提交
:help        # 别名 :h
:reset
:quit        # 别名 :q
```

隐藏别名：`:q`/`:h`/`:d`/`:t`（分别对应 `:quit`/`:help`/`:doc`/`:type`）。每行输出形如 `=> <值> : <类型>`；多行块在空行处提交。若 `:load <文件>` 指定的文件不存在，仅向 stderr 报告并保持会话状态不变（退出时退出码仍为 0）。`--format viterm` 在 stdout 上输出 `hello`/`text`/`diag`/`bye` 框架；`vis repl:` 类错误仍以纯文本形式输出到 stderr。`--lang vi|en|ja|zh|ko`（或 `VIS_LANG`、`vis.toml` 中的 `[diagnostics] lang`）用于翻译具有消息模板的 `VSxxxx` 诊断（包括文本与 `diag` 框架）；优先级为 `--lang` > `VIS_LANG` > `vis.toml` > `vi`；会话命令（如 `:help`）及用法提示仍保持越南语。 在 TTY 中，命令历史会追加到 `$VIS_HOME/repl-history`（默认 `$HOME/.vis/repl-history`，新文件权限 `0600`）并在下次会话加载（`ST-1412`）；`--history <文件>` 选择其他文件，`--no-history` 禁用，管道/非 TTY 不写历史。

REPL 仅在加载 + 类型检查 + 执行均成功时才提交状态；错误不会丢失既有变量。文件级状态跨轮次保留，包括 `if`/`for`/表达式/函数调用中的变更；`let`/`var` 初始化表达式不会重复执行。`:load <文件>` 将整个文件作为同一会话中的一个原子块加载（类型或运行时错误不会破坏既有绑定，失败轮次的变更不会提交）。`fn main` 只是普通函数，不会在每轮自动执行（需要时可手动调用 `main()`）；REPL 支持顶层 `await`，包括对上一轮创建的任务 await（ST-1372）。`:doc <名称>` 会先查阅会话内声明（函数、record、enum、alias/newtype、常量、trait、`Type.method` 的 impl/trait 方法、`Type.field` 字段、`Enum.Variant` 变体、保留 `--名称`/`...rest: T` 的 `extern cmd` 声明），再回退到 std/方法/当前内置函数（仅有 `panic`），无需离开会话。`:doc std.<module>` / `:doc std.<module>.<fn>` 是 `:doc <module>[.]` / `:doc <module>.<fn>` 的别名（例如 `:doc std.str` 列出 `str.*`，`:doc std.str.split` 显示签名）。`:doc <receiver>.`（如 `:doc list.`、`:doc Diem.`）会列出所有匹配成员（对七种时间类型，`:doc Instant.`/`:doc PlainDate.`/`:doc timezone.` 等还会列出带对应 `std/time` 签名的 method sugar — `ST-1406`；`:doc Instant.epoch_ms`/`:doc PlainDate.add_days` 也能解析别名 — `ST-1413`）：`std/<receiver>.*` 函数、核心 `METHODS`（包括通用 `show` 的 `*.`）、record 字段、enum 变体（无字段或带字段）及会话内 impl/trait 方法，其中 `:doc std.` 以 `std.<module>  std/<module> (N hàm)` 列出全部 34 个标准模块；按完整标签去重并按字节排序，未知接收者仍按原样报错。在 TTY 环境下，**Tab** 可补全 `:` 命令（`:type`、`:doc`、`:env`、`:load`、`:reset`、`:help`、`:quit`）、`:load` 的路径、`:doc` 参数（std/builtin/method 名称以及会话内声明/方法/字段/变体，包括点号后的 `str.upp`/`Diem.to`/`Diem.x`/`Mau.Do`）、基于类型上下文的 record/enum/变量字段以及会话名称；多个候选项时会向 stderr 输出简短列表（不污染 stdout），而在缩进位置按下 Tab 仍会插入 4 个空格。自 `ST-1399` 起，`use`/`from … use` 语句与其他声明一样保留在会话前缀中，后续轮次仍可使用导入的模块；语法、类型和运行时诊断在文本输出与 `viterm` 的 `diag` 框架中均带有真实的 `file:line:column` 位置（虚拟文件 `-`）。`:doc <module>`（例如 `:doc time`）无需 `std.` 前缀即可列出标准模块成员。

> **关于状态持久性**：后续输入会恢复会话的**文件级环境**，因此函数/循环内部的变更（如 `inc()`、`for …: c = c + 1`、`xs.push(v)`）会在后续轮次中保留。`let`/`var` 的初始化表达式**不会**重复执行，因此副作用不会重复发生。`:reset` 会同时清除前缀与会话环境。

## 7. 包与依赖管理

```sh
vis add mypkg@^1.0.0
vis add github:user/repo@v0.2.0
vis add mylib --path ../mylib
vis remove mypkg
vis sync [--locked|--frozen|--offline] [--dry-run] [--verify-store]
vis update [mypkg] [--dry-run]
vis pkg vendor
vis pkg list --json
vis pkg tree --json
vis pkg outdated
vis pkg verify
vis pkg pack -o mypkg.tar.gz
vis pkg pack --dry-run         # 仅计算哈希并输出；不写入文件
vis pkg publish --registry ./registry
vis pkg keygen -o keys
vis pkg gc --dry-run --root .
```

- `vis.toml` 是唯一事实来源（并包含供 `visup` 使用的 `[toolchain].vis`）；`vis.lock` v4（TOML）以 MVS 方式固定多主版本依赖，并记录 `archive_sha256`/`tree_sha256`；全局存储位于 `$VIS_HOME/store/pkg/`。
- `vis add`/`remove`/`update` 以原子方式更新 `vis.toml` + `vis.lock`；`--registry <目录|URL>` 与 `--registry-key` 用于选择来源；`vis sync --locked/--frozen` 执行严格的锁文件检查。`add`/`remove`/`update` 支持 `--dry-run`（在内存中求解、输出计划，**不写入** `vis.toml`/`vis.lock`/store——但仍可能像 `sync`/`lock` 一样访问网络并写入 `$VIS_HOME/cache/`）；`--verify-store` 仅可用于 `vis sync`（同步后对所有包进行深度校验，若 store 被篡改则报告 `VS0707`）或 `vis pkg verify`；`sync --dry-run --verify-store` 会被明确拒绝。
- 所有包管理错误均以 `vis pkg: …`/`vis add: …` 形式输出并返回退出码 2（加载阶段的 `VS07xx` 除外）。
- HTTPS registry 需要 Ed25519 密钥（通过 `--registry-key`、`VIS_PKG_KEYS`、`VIS_REGISTRY_KEY` 或 `[trust].keys` 指定）；`--allow-unsigned-local` 仅对本地目录/loopback registry 放宽签名要求。

## 8. WASI 插件

```sh
vis plugin check plugin.wasm --cap-dir ./data=rw
vis plugin run plugin.wasm add int:2 int:3 --cap-dir ./data=ro
```

- 支持 ABI **v1/v2/v3**（`VIS_PLUGIN_ABI_V3 = 3`，向后兼容 V1/V2）：插件必须导出且仅导出一个 marker `vis_plugin_abi_v1`/`v2`/`v3`，在 `abi` 模式下返回对应的 handshake `VIS_PLUGIN_ABI_V1=1`/`V2=2`/`V3=3`，并在 manifest 中声明 `abi=1|2|3`；三层必须一致，不一致、缺失/重复 marker 或未知 ABI 都会报 `VS0501`。
- `vis plugin check` 输出 `plugin:`、`abi: <1|2|3>`、`runtime:`、函数列表、`cap yêu cầu:`；对于 v3 manifest，若声明了 `timeout_ms:`、`memory_max:`、`fuel:` 也会一并输出。
- Manifest ABI v3 新增可选键（仅 `abi=3` 合法；在 v1/v2 manifest 中使用 v3 键会报 `VS0501`）：`timeout_ms` 取 `1..=120000`（默认 20000；runner 对每次 `call` 实际执行该期限，超时会杀掉子进程并报 `VS0501`）、`memory_max` 取 `1..=4294967296` 字节（静态检查 wasm 第 5 节 memory 的最小/最大页数，并按运行时**动态强制**：wasmtime `-W max-memory-size`、Python `Store.set_limits`、Node `--wasm-max-mem-pages`）、`fuel` 取 `1..=1000000000000`（在 wasmtime CLI/Python wasmtime 动态强制；Node 等无法强制的运行时按 **fail-closed** 返回 `VS0501`，不会静默忽略限制 — `ST-1401`）。未知/重复/越界键或缺少 `ok`/`module=`/`abi=` 均报 `VS0501`。
- Manifest 的 `cap=<Kind>;ro|rw`（或 `read`/`write`）仅接受 `Kind` ∈ `Dir|File|Net|Proc|Env|Term`；未知或重复类型以及未知权限均报 `VS0501`。**限制/非目标：** bytes streaming 尚未实现；WASI 沙箱仍然只授予 `cap[Dir]`，不提供 net/proc/env/term/sqlite。
- 参数值格式：`int:5`、`str:abc`、`bool:true`、`float:1.5`、`bytes:<hex>`、`unit`；无前缀时视为 `str`。
- `--cap-dir` 将 `cap[Dir]` 授予 `/cap0`、`/cap1` 等挂载点；默认为 `ro`。
- `--strict-caps`/`--sandbox` 会在读取文件前硬性禁止动态插件（`VS0604`）。
- `--lang vi|en|ja|zh|ko`（或 `VIS_LANG`/wasm 文件附近的 `[diagnostics] lang`）可将插件加载/调用错误翻译为对应 `VSxxxx` 代码的短消息。

## 9. 缓存、环境诊断与版本信息

```sh
vis cache --path
vis cache --clear
vis doctor            # vis/os/arch/sqlite/features
vis doctor --json
vis version --json
```

`vis doctor` 不读取环境变量/文件/网络；其输出是确定性的，适合用于 CI。

## 10. 项目初始化与脚手架

```sh
vis new ung-dung --template bin   # bin|lib|cli|http|etl
vis init [--lib|--bin]            # 在当前目录初始化 vis.toml + .gitignore（不覆盖源代码）
```

`vis new --template` 提供 5 种可直接运行的项目骨架（`vis check`/`vis test` 均可通过，每种骨架均包含 `vis.toml`、`.gitignore`、`README.md`、`tests/smoke.vis`）：

- `bin`：`src/main.vis` hello 示例。
- `lib`：`src/lib.vis` 门面（`pub use ./greet`）+ `src/greet.vis`。
- `cli`：使用 `std/args` + `proc.exit` 以返回真实退出码。
- `http`：`http.serve_once` + `http.resp`，端口取自 argv（例如 `vis run -- 8080`，随后执行 `curl -i http://127.0.0.1:8080/health`）。
- `etl`：读取 stdin，计算总和/平均值。

`vis init [--lib|--bin]` 在当前目录创建 `vis.toml` 与 `.gitignore`，且不会覆盖既有源代码。

## 11. 语言服务器与 Shell 补全

```sh
vis lsp --stdio                   # 面向编辑器的 Language Server
vis completion bash               # 输出 bash 补全脚本
vis completion zsh                # 输出 zsh 补全脚本
vis completion fish               # 输出 fish 补全脚本
```

`vis lsp --stdio` 启动语言服务器，供 VS Code 扩展等编辑器集成使用。它在 stdio 上运行 JSON-RPC 2.0 Language Server（`Content-Length` 帧、`initialize`/`shutdown`/`exit` 生命周期、文档/工作区方法、本地模块的 `textDocument/documentLink` 与 `publishDiagnostics`）；补全/快速修复通过 `additionalTextEdits` 自动插入 `use std/<module>`（不重复，共用 `goi_y` 助手 — `ST-1374`）；完整规范见 [`lsp-jsonrpc.md`](../vi/lsp-jsonrpc.md)（越南语正本）。

`vis completion <bash|zsh|fish|powershell>` 将对应 shell 的补全脚本输出到 stdout（退出码 0）。安装示例：

```sh
# bash
source <(vis completion bash)

# zsh
vis completion zsh > "${fpath[1]}/_vis"
```

## 12. 错误代码解释：`vis explain`

```sh
vis explain VS0412
vis explain --long VS0301         # 附加“原因”与“修复方式”（常见代码）
vis explain --search chia         # 按关键词搜索代码（覆盖全部 5 种语言）
vis explain VS0412 --lang en
vis explain VS0412 --lang all     # 同时显示 vi + en + ja + zh + ko
vis explain --list --json
```

- 59 个代码均提供 vi/en/ja/zh/ko 描述；`--lang vi|en|ja|zh|ko` 适用于 `explain` **以及** `check`/`run` 的诊断输出；`--lang all` 仅适用于 `vis explain`。
- `VIS_LANG=vi|en|ja|zh|ko` 可为 `vis explain`、`check`/`run` 的诊断消息以及 `vis check --json --with-help` 的 `cause`/`fix` 设定**默认语言**；`--lang` 优先于环境变量，无效值将被忽略。若未指定环境变量/选项，则使用当前目录/首个输入文件附近 `vis.toml` 中的 `[diagnostics] lang`。对于 45 个结构化 `MsgId` 模板 + ST-1242 的 631 条 Tier-1 目录模板，`check`/`run`（以及 `repl`/`bundle`/`doc`）的 `message` 可被翻译；`vis fmt` 自 ST-1294 起通过 `FmtError` 携带 `msg_id`/`args`，按 5 语言目录翻译详细信息（无目录模板的词法诊断使用该代码的短消息）；建议标题 `suggestion.title`/`--fix --dry-run` 也遵循 `--lang`（ST-1254）。在非越南语下尚无模板或缺少参数的变体将回退为该代码的短消息（细节有所损失），而 `vi` 保留原始消息。
- `--lang all` 与单个代码配合使用时输出 5 行；与 `--list` 配合使用时分为 5 个块：`# vi`/`# en`/`# ja`/`# zh`/`# ko`。`--json` 尚不支持 `all`（以保持单行机器可读契约）。
- `--long`（仅用于单个代码，且不可与 `--list` 同用）会按 `--lang` 额外输出**原因**与**修复方式**；`--json` 则额外包含 `cause`/`fix`。当前代码手册中的 **59 个代码**均提供长描述（以 `vis explain --list` 的动态计数为准）；手册之外的代码视为用法错误（退出码 2）。此处为**代码手册**，不替代程序自身的诊断输出。
- `--search <关键词>` 按**代码、简短描述或 `--long` 的原因/修复文本**在全部五种语言中筛选 59 个代码（不区分大小写；以空格分隔的多个词为 AND）；无匹配时不输出内容并以退出码 **0** 结束（`--json` 返回 `{"codes":[]}`）；`--lang all` 时分为五个块。不可与代码参数/`--list`/`--long` 同时使用（退出码 2）。
- 程序诊断（`vis check`/`vis run`/`vis repl`/`vis bundle`/`vis doc`）已对 45 个结构化 `MsgId` 模板 + 631 条 Tier-1 目录模板读取 `--lang`/`VIS_LANG`/`[diagnostics] lang`；`vis fmt` 也通过 `FmtError` 的 `msg_id`/`args` 使用 5 语言目录的详细信息（ST-1294；无目录模板的词法诊断使用短消息）。尚无模板或缺少参数时，非越南语回退为该代码的短消息，`vi` 保留原始消息。关于覆盖范围，请参阅[多语言诊断](../vi/chan-doan-da-ngu.md)。

## 13. 退出码

| 退出码 | 含义 |
|---:|---|
| `0` | 成功，无诊断 |
| `1` | 存在诊断（`check`/编译器）、`main` 返回 `Err`、测试失败，或 `fmt --check` 发现需要修正的格式 |
| `2` | 语法/类型/权限错误或命令行用法错误（包括 `run` 遇到语法/类型错误；能力被拒绝 `VS0604` 亦为 `2`） |
| `3` | 无法强制启用内核沙箱 |
| `4` | `--sandbox-check` 无法读取 LSM 状态 |
| `101` | 运行时陷阱（`VS05xx`） |
| `130` | 在 REPL 中收到 Ctrl-C |

## 14. 最小 CI 示例

```sh
set -eu
vis fmt --check src/
vis check --json app.vis > check.json || { cat check.json; exit 1; }
vis test --json --fail-fast --jobs 4
```

上述示例适用于 `sh`（Linux/macOS/Git Bash）。在 PowerShell 中，请先设置 `$ErrorActionPreference = "Stop"`，再执行等价的三条 `vis` 命令。

对于 GitHub Actions，可通过 `install.sh`/`install.ps1` 安装（参见[快速开始](guide/getting-started.md)），随后执行上述三条命令；CI 机器上无需安装 `cargo`。

## 15. 快速索引

- CLI 完整规范：[`SPEC.md`](../SPEC.md) 第 9 节（单文件打包：第 9.2b 节）。
- 多文件打包为 `.visb`：[`xu-ly-du-an.md`](../vi/xu-ly-du-an.md) 第 8 节。
- 安装与 `visup`：[`VISUP.md`](../VISUP.md)。
- 退出码/ABI 契约：[`COMPATIBILITY.md`](../COMPATIBILITY.md)。
