<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 跟着导览学习 - 23 节即点即跑的课程

[Tiếng Việt](../../vi/guide/tour.md) · [English](../../en/guide/tour.md) · [日本語](../../ja/guide/tour.md) · **简体中文** · [한국어](../../ko/guide/tour.md)

导览按学习顺序排列 23 节课：每节新增一两个概念，并复用前面学过的内容。按**在练习场运行本课**即可把该课的完整源码载入编辑器并当场运行--无需安装。遇到错误请查看**常见错误**。

每节课下方的预期输出列出了该课必须打印的字符串；在 stdout 窗格中看到它们，就说明该课运行正确。

## 第1课 - 你好（级别 1/5）

用 print 打印你的第一行文字。

<!-- vis:example id="xin-chao" -->

你会看到： `你好，ViScript！`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=xin-chao)

## 第2课 - 可变变量：var、const 与范围循环（级别 1/5）

`var` 可以重新赋值而 `let` 不行，`const` 是带类型的常量；`for i in 0..4` 从 0 跑到 3（不含 4），而 `0..=3` 包含 3。

<!-- vis:example id="var-vong-lap" -->

你会看到： `0..4 的总和：6`, `0..=3 的总和：6`, `倒计时：3`, `运费：30000`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=var-vong-lap)

## 第3课 - 带单位的数字（级别 1/5）

探索带单位的数字：容量与时长的跨单位加法依然得到正确结果。

<!-- vis:example id="don-vi" -->

你会看到： `2.02kb`, `2h30m`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=don-vi)


## 第4课 - Unicode 文本（级别 2/5）

字符串是 Unicode，可安全打印带声调或非拉丁文字；标识符仍使用英文。

<!-- vis:example id="ten-tieng-viet" -->

你会看到： `你好，小明！`, `城市：北京`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=ten-tieng-viet)

## 第5课 - 读取键盘输入（级别 2/5）

用 io.eprint 提示、用 io.read_line 读取一行输入。

<!-- vis:example id="nhap-ban-phim" -->

你会看到：输入框为空时显示 `你好，朋友！`；在练习场的输入框中填入 `小明` 和 `28`，结果则是 `你好，小明！` 和 `年龄：28`。

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=nhap-ban-phim)

## 第6课 - 你的第一个函数（级别 2/5）

定义一个类型明确的函数，用它向某人问好并求平方。

<!-- vis:example id="ham" -->

你会看到： `你好，小明，下次见！`, `49`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=ham)

## 第7课 - 列表与变换（级别 2/5）

用 map、filter 和 sum 变换并归约一列数字。

<!-- vis:example id="danh-sach" -->

你会看到： `[2, 4, 6, 8]`, `10`, `Some(1)`, `None`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=danh-sach)

## 第8课 - Unicode 字符串（级别 2/5）

把字符串拆成 Unicode 字符、反转，并判断是否为回文。

<!-- vis:example id="chuoi-unicode" -->

你会看到： `tpircSiV`, `madam palindrome=true`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=chuoi-unicode)

## 第9课 - 列表与 map 的聚合（级别 3/5）

用 reduce 求和、降序排序，并反转地区代码 map。

<!-- vis:example id="tong-hop" -->

你会看到： `总计：305`, `反转编码：{1: 北方, 2: 南方, 3: 中部}`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=tong-hop)

## 第10课 - 版本校验（级别 3/5）

与最低版本比较，并判定为通过、过旧或无效。

<!-- vis:example id="version-gate" -->

你会看到： `1.10.0-rc.1 达标`, `01.0.0 不合法`, `已忽略构建元数据：0`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=version-gate)

## 第11课 - 销售报告（级别 3/5）

按地区分组统计销售额、计数频率，并使用 gcd、lcm 与素数判定。

<!-- vis:example id="bao-cao-so" -->

你会看到： `北方: 240`, `总计：520`, `97 是素数吗？true`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=bao-cao-so)

## 第12课 - 内存 TSV 报告（级别 4/5）

从字符串读取 TSV、按地区汇总收入，再写回 TSV。

<!-- vis:example id="tsv-report" -->

你会看到： `北方	150`, `南方	95`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=tsv-report)

## 第13课 - 日志分析（级别 4/5）

用正则解析日志行，统计日志级别，汇总时长与错误。

<!-- vis:example id="log-analyzer" -->

你会看到： `行数=5 错误=2 总毫秒=145`, `INFO=3`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=log-analyzer)

## 第14课 - TOML 与 JSON 配置（级别 4/5）

读取基础 TOML 配置，叠加 JSON 合并补丁，打印合并后的配置。

<!-- vis:example id="toml-config" -->

你会看到： `port=9090`, `tls=true`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=toml-config)

## 第15课 - 班级报告（综合）（级别 5/5）

综合 Student 记录、可选成绩与错误结果，生成带等级的报告。

<!-- vis:example id="bao-cao-lop" -->

你会看到： `小安：9 分（优秀）`, `小明：8 分（良好）`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=bao-cao-lop)

## 第16课 - 记录与 with 更新（级别 3/5）

定义三字段记录、用 {...} 构造值、用函数合计价格，并用 with 更新。

<!-- vis:example id="ban-ghi-with" -->

你会看到： `T恤衫: 120 x 3 = 360`, `T恤衫: 120 x 5 = 600`, `原对象还有 3 件`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=ban-ghi-with)

## 第17课 - 用 Result 受控报错（级别 3/5）

用 Result[T, E] 返回 Ok 或 Err 而不崩溃。本课演示 match 驱动的处理。

<!-- vis:example id="ket-qua-result" -->

你会看到： `10 / 2: Ok = 5`, `7 / 0: Err = 不能除以 0（分子 = 7）`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=ket-qua-result)

## 第18课 - 枚举与条件 match（级别 4/5）

定义带数据变体的 enum（一个变体含两个字段），用 match 计算面积。

<!-- vis:example id="enum-match" -->

你会看到： `12.56`, `大圆 (r=20)`, `正方形 4 x 4`, `空`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=enum-match)

## 第19课 - 闭包与高阶函数（级别 4/5）

Lambda 捕获外层变量，并可作为函数值传入 map/filter/reduce。本例对列表求和、用集合去重。

<!-- vis:example id="closure-ham-bac-cao" -->

你会看到： `乘以 factor=3：[3, 6, 9, 12, 15, 18]`, `总计（reduce + lambda）：21`, `频次 小安=3，小平=2，小芝=1`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=closure-ham-bac-cao)

## 第20课 - 用 spawn/await 异步（级别 4/5）

用 spawn 创建任务、用 await 等待，值在任务间流动。本例文件本身逐步讲解。

<!-- vis:example id="bat-dong-bo-async" -->

你会看到： `已创建 2 个任务`, `t1 结果 = 10`, `总计 = 30`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=bat-dong-bo-async)

## 第21课 - Trait 与 impl（级别 5/5）

声明一个单方法 trait；两个不同类型通过 impl Trait for Type 实现它，并都派生 Show。

<!-- vis:example id="trait-impl" -->

你会看到： `小安 得了 9 分`, `小兰 教授 数学`, `学生：小安 得了 9 分`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=trait-impl)

## 第22课 - 用 dyn Trait 做动态分发（级别 5/5）

`list[dyn Showable]`同时装学生和老师：循环无需区分具体类型就能统一调用 `render()`，一个接收 `dyn Showable` 的函数取代了每种类型一个函数的做法。

<!-- vis:example id="dyn-trait" -->

你会看到： `小安 得了 9 分`, `小兰 教授 数学`, `介绍：小安 得了 9 分`, `小组人数：2`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=dyn-trait)

## 第23课 - chan 通道（级别 5/5）

`produce` 任务通过 `chan[int](4)` 通道发送三个值后调用 `close()`；主程序用 `recv()` 按 FIFO 接收并累加，直到收到 `None`。

<!-- vis:example id="kenh-chan" -->

你会看到： `收到 10`, `共收到 3 个值，总计 = 60`.

[在本练习场运行本课](https://viscript.vifast.org/zh/playground?lesson=kenh-chan)

---

## `v0.13.0` 补充说明（2026-12-19 发布）

除上面的课程外，`v0.13.0` 还新增（参见 [`../../SPEC.md`](../../SPEC.md) 与
[`../../vi/nang-cap-0.12-len-0.13.md`](../../vi/nang-cap-0.12-len-0.13.md)）：

- `std/time`：`time.zone_offset(ms, tz)` / `time.format_rfc3339_zone(ms, tz)` 支持 IANA/DST（读取 TZif；
  缺少 tzdb/Windows/WASI ⇒ `Err`；尚无 `datetime`/`instant`/`timezone` 一等类型）。
- `stream[T]`：22 个核心方法（新增 `flat_map`、`take_while`、`drop_while`、`enumerate`、`chain`、`zip`、
  `fold`、`any`、`all`、`find`、`last`、`nth`，以及 `ST-1415` 的 `try_collect`/`try_for_each`
  （对 `stream[Result[T,E]]` 遇到 `Err` 提前停止）；自 `ST-1423` 起 `flat_map` 也接受返回 `stream[U]` 的回调并惰性展平）。
- `type`/`enum` 支持 `derives Default, Ord, Hash`：`T.default()`/`T.default[int]()`、`x.cmp(y)`、`x.hash()`、
  约束 `[T: Ord]`/`[T: Hash]`；无 `#[default]` 属性；`float`/`fn` 在 `Ord`/`Hash` 中被拒绝。
- `vis run --profile <文件>` 在运行时后写入单行 JSON 概要（最小子集，不含 DAP/覆盖率）。
