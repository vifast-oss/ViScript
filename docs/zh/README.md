<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ViScript 文档（简体中文）

[Tiếng Việt](../README.md) · [English](../en/README.md) · [日本語](../ja/README.md) · **简体中文** · [한국어](../ko/README.md)

## 范围

本页面提供 ViScript 文档的简体中文入口（索引）。本文档用于导读，不构成规范性规范本身。

## 建议阅读顺序

| 步骤 | 文档 | 目的 |
|---|---|---|
| 1 | [快速开始](guide/getting-started.md) | 安装、运行第一个程序、CLI 退出码约定。 |
| 2 | [语法导览](tour.md) | 类型、`Option`/`Result`、`enum`/`match`、trait、并发等核心概念。 |
| 3 | [CLI 参考](cli.md) | 命令体系与常用参数。 |
| 4 | [标准库概览](stdlib-overview.md) | 标准库模块总览（`v0.56.0` 为 665 个函数 / 35 个模块（无 API 变更）；历史 `v0.55.0` 为 665/35、`v0.51.0` 为 665/35、`v0.49.0` 为 665/35、`v0.48.0` 为 665/35、`v0.47.0` 为 665/35、`v0.46.0` 为 665/35、`v0.45.0` 为 665/35、`v0.44.0` 为 665/35、`v0.43.0` 为 665/35、`v0.42.0` 为 663/35、`v0.41.0` 为 661/35、`v0.40.0` 为 657/35，`v0.39.0` 为 654/35，`v0.38.0` 为 648/35，`v0.37.0` 为 643/35，`v0.36.0` 为 642/35，`v0.35.0` 为 641/35，`v0.34.0` 为 640/35，`v0.33.0` 为 639/35，`v0.32.0` 为 637/35，`v0.31.0` 为 635/35，`v0.30.0` 为 632/35，`v0.29.0` 为 630/35，`v0.28.0` 为 627/35，`v0.27.0` 为 624/35，`v0.26.0` 为 621/35，`v0.25.0` 为 618/35，`v0.24.0` 为 615/35，`v0.23.0` 为 612/35，`v0.22.0` 为 610/35，`v0.21.0` 为 608/35，`v0.20.0` 为 605/35，`v0.19.0` 为 603/35，`v0.18.0` 为 601/35，`v0.17.0` 为 599/35，`v0.16.0` 为 597/35，`v0.15.0` 为 594/35，`v0.14.0` 为 565/34，`v0.13.0` 为 502/34，`v0.12.0` 为 461/29）。 |
| 5 | [Web 导览](guide/tour.md) | 23 节即点即跑课程（与网页共用原稿）。 |
| 6 | [常见错误](guide/common-errors.md) | 退出码与常见修复（与网页共用原稿）。 |

## 规范性参考

- 语言规范：[`../SPEC.md`](../SPEC.md)
- 词法规范：[`../SPEC-lex.md`](../SPEC-lex.md)
- 兼容性契约：[`../COMPATIBILITY.md`](../COMPATIBILITY.md)

## 说明

- 当前文档对应发布版本：`v0.90.0`（2026-12-26；架构与性能（扩展 `bytes` 的 `eq_ignore_ascii_case`/`strip_*`/`remove_*`/`to_ascii_*` 快速路径）、无 API/ABI 变更、无兼容性破坏；发布二进制 A/B interp 21 组：bytesaffix 293→148 ms (−49.49%, 145 ms), strreplace −3.57% (2 ms), collops +4.55% (3 ms), strmisc +2.11% (2 ms), strsplit −1.68% (3 ms), strlookup +1.35% (3 ms), listmap +1.17% (2 ms), bytesidx +0.89% (1 ms), bytesops 0.00%, strparse −1.32% (2 ms), strmeta 0.00%, strupplow −1.89% (1 ms), strtrims −2.17% (1 ms), strpreds/strascii/strstarts 0.00%, strends −1.82% (1 ms), strcontains 0.00%, listbench47 −0.93% (1 ms), showbench46 −1.11% (4 ms layout), pushbench +1.28% (1 ms), setaddbench 0.00%, mapinsbench +2.99% (2 ms), opt-bench −4.17% (1 ms), mapbench 0.00%，stdout 一致；`API-STD = 665/35` 不变；历史 `v0.89.0 = 665/35`、`v0.88.0 = 665/35`；无 `vis migrate`）。
- `0.89` → `v0.90.0` 升级指南（候选发布 2026-12-26，越南语，扩展 `bytes` 的 `eq_ignore_ascii_case`/`strip_*`/`remove_*`/`to_ascii_*` 快速路径，`API-STD 665/35` 不变，无 `vis migrate`）：[`../vi/nang-cap-0.89-baffix-0.90.md`](../vi/nang-cap-0.89-baffix-0.90.md)。
- `0.88` → `v0.89.0` 升级指南（上一版 2026-12-26，越南语，双参数 `str.replace`/`replace_first`/`replace_last` 快速路径，`API-STD 665/35` 不变，无 `vis migrate`）：[`../vi/nang-cap-0.88-replace-0.89.md`](../vi/nang-cap-0.88-replace-0.89.md)。
- `0.87` → `v0.88.0` 升级指南（上一版 2026-12-26，越南语，无参数 `map.keys`/`values`、`list.reverse`、`bytes.hex`/`list`/`reverse` 快速路径，`API-STD 665/35` 不变，无 `vis migrate`）：[`../vi/nang-cap-0.87-coll-0.88.md`](../vi/nang-cap-0.87-coll-0.88.md)。
- `0.86` → `v0.87.0` 升级指南（上一版 2026-12-26，越南语，整合 `str` 快速路径并新增 `split`/`trim_matches`/`lines`/`split_whitespace`，`API-STD 665/35` 不变，无 `vis migrate`）：[`../vi/nang-cap-0.86-misc-0.87.md`](../vi/nang-cap-0.86-misc-0.87.md)。
- `0.85` → `v0.86.0` 升级指南（上一版 2026-12-26，越南语，扩展 `str` 的 `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches` 快速路径，`API-STD 665/35` 不变，无 `vis migrate`）：[`../vi/nang-cap-0.85-split-0.86.md`](../vi/nang-cap-0.85-split-0.86.md)。
- `0.84` → `v0.85.0` 升级指南（上一版 2026-12-26，越南语，扩展单参数 `str` 的 `find`/`rfind`/`count`/`strip_prefix`/`strip_suffix` 快速路径，`API-STD 665/35` 不变，无 `vis migrate`）：[`../vi/nang-cap-0.84-str-0.85.md`](../vi/nang-cap-0.84-str-0.85.md)。
- `0.83` → `v0.84.0` 升级指南（上一版 2026-12-26，越南语，单参数 `list`/`map`/`bytes` 查询快速路径，`API-STD 665/35` 不变，无 `vis migrate`）：[`../vi/nang-cap-0.83-lookup-0.84.md`](../vi/nang-cap-0.83-lookup-0.84.md)。
- `0.81` → `v0.83.0` 升级指南（上一版 2026-12-26，越南语，扩展 `bytes.index_of`/`count` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.82-bidx-0.83.md`](../vi/nang-cap-0.82-bidx-0.83.md)。
- `0.81` → `v0.82.0` 升级指南（上一版 2026-12-26，越南语，单参数 `bytes` 谓词族快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.81-bytes-0.82.md`](../vi/nang-cap-0.81-bytes-0.82.md)。
- `0.79` → `v0.81.0` 升级指南（上一版 2026-12-26，越南语，无参数 `str.parse_int`/`str.parse_float`/`str.parse_bool` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.80-parse-0.81.md`](../vi/nang-cap-0.80-parse-0.81.md)。
- `0.79` → `v0.80.0` 升级指南（上一版 2026-12-26，越南语，无参数 `str.byte_len`/`str.char_count`/`str.reverse` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.79-meta-0.80.md`](../vi/nang-cap-0.79-meta-0.80.md)。
- `0.78` → `v0.79.0` 升级指南（上一版 2026-12-26，越南语，无参数 `str.upper`/`str.lower` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.78-upper-0.79.md`](../vi/nang-cap-0.78-upper-0.79.md)。
- `0.77` → `v0.78.0` 升级指南（上一版 2026-12-26，越南语，无参数 `str.trim`/`trim_start`/`trim_end` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.77-trim-0.78.md`](../vi/nang-cap-0.77-trim-0.78.md)。
- `0.76` → `v0.77.0` 升级指南（上一版 2026-12-26，越南语，无参数 `str` 谓词族快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.76-pred-0.77.md`](../vi/nang-cap-0.76-pred-0.77.md)。
- `0.75` → `v0.76.0` 升级指南（上一版 2026-12-26，越南语，无参数 `str.is_ascii()` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.75-isascii-0.76.md`](../vi/nang-cap-0.75-isascii-0.76.md)。
- `0.74` → `v0.75.0` 升级指南（上一版 2026-12-26，越南语，单参数 `str.starts_with`/`ends_with` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.74-prefix-0.75.md`](../vi/nang-cap-0.74-prefix-0.75.md)。
- `0.73` → `v0.74.0` 升级指南（上一版 2026-12-26，越南语，单参数 `str.contains(sub)` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.73-contains-0.74.md`](../vi/nang-cap-0.73-contains-0.74.md)。
- `0.72` → `v0.73.0` 升级指南（上一版 2026-12-26，越南语，通过 `StdId::from_name` 实现 `sig_of(std/*)` O(1) 查找，无 `vis migrate`）：[`../vi/nang-cap-0.72-std-lookup-0.73.md`](../vi/nang-cap-0.72-std-lookup-0.73.md)。
- `0.71` → `v0.72.0` 升级指南（上一版 2026-12-26，越南语，单参数 `set.add(v)`/`set.remove(v)` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.71-set-add-0.72.md`](../vi/nang-cap-0.71-set-add-0.72.md)。
- `0.70` → `v0.71.0` 升级指南（上一版 2026-12-26，越南语，单参数 `list.push(v)` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.70-push-0.71.md`](../vi/nang-cap-0.70-push-0.71.md)。
- `0.69` → `v0.70.0` 升级指南（上一版 2026-12-26，越南语，`call_hfn_than` 临时 `Vec` 池，无 `vis migrate`）：[`../vi/nang-cap-0.69-pool-0.70.md`](../vi/nang-cap-0.69-pool-0.70.md)。
- `0.68` → `v0.69.0` 升级指南（已发布 2026-12-26，越南语，单参数 `set.union/intersect/diff` + `set` helper 合并，无 `vis migrate`）：[`../vi/nang-cap-0.68-set-0.69.md`](../vi/nang-cap-0.68-set-0.69.md)。
- `0.66` → `v0.68.0` 升级指南（已发布 2026-12-26，越南语，单参数 `set.has(k)` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.67-len-0.68.md`](../vi/nang-cap-0.67-len-0.68.md)。
- `0.66` → `v0.67.0` 升级指南（已发布 2026-12-26，越南语，无参 `.is_empty()` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.66-len-0.67.md`](../vi/nang-cap-0.66-len-0.67.md)。
- `0.65` → `v0.66.0` 升级指南（已发布 2026-12-26，越南语，ASCII 字符串 `.len()` 加速，无 `vis migrate`）：[`../vi/nang-cap-0.65-len-0.66.md`](../vi/nang-cap-0.65-len-0.66.md)。
- `0.64` → `v0.65.0` 升级指南（已发布 2026-12-26，越南语，单参数 `map.get`/`has` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.64-len-0.65.md`](../vi/nang-cap-0.64-len-0.65.md)。
- `0.63` → `v0.64.0` 升级指南（已发布 2026-12-26，越南语，无参 `.len()` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.63-len-0.64.md`](../vi/nang-cap-0.63-len-0.64.md)。
- `0.62` → `v0.63.0` 升级指南（已发布 2026-12-26，越南语，简单变量复合赋值 `x += rhs` 快速路径，无 `vis migrate`）：[`../vi/nang-cap-0.62-len-0.63.md`](../vi/nang-cap-0.62-len-0.63.md)。
- `0.61` → `v0.62.0` 升级指南（已发布 2026-12-26，越南语，十进制整数字面量快速路径 + 无 `_` 浮点数免临时分配，无 `vis migrate`）：[`../vi/nang-cap-0.61-len-0.62.md`](../vi/nang-cap-0.61-len-0.62.md)。
- `0.60` → `v0.61.0` 升级指南（2026-12-26，越南语，`xs[i]=v` 直接写 env 槽，无 `vis migrate`）：[`../vi/nang-cap-0.60-len-0.61.md`](../vi/nang-cap-0.60-len-0.61.md)。
- `0.59` → `v0.60.0` 升级指南（2026-12-26，上一版，`HExpr::Interp` O(1) 容量估算，无 `vis migrate`）：[`../vi/nang-cap-0.59-len-0.60.md`](../vi/nang-cap-0.59-len-0.60.md)。
- `0.56` → `v0.57.0` 升级指南（2026-12-26，上一版，拆分 `worker_tick`，无 `vis migrate`）：[`../vi/nang-cap-0.56-len-0.57.md`](../vi/nang-cap-0.56-len-0.57.md)。
- `0.55` → `v0.56.0` 升级指南（2026-12-26，上一版，拆分 `charge`，无 `vis migrate`）：[`../vi/nang-cap-0.55-len-0.56.md`](../vi/nang-cap-0.55-len-0.56.md)。
- `0.54` → `v0.55.0` 升级指南（2026-12-26，越南语，预算关闭时跳过 `charge`，无 `vis migrate`）：[`../vi/nang-cap-0.54-len-0.55.md`](../vi/nang-cap-0.54-len-0.55.md)。
- `0.53` → `v0.54.0` 升级指南（2026-12-26，越南语，`x = x + rhs` fast-path，无 `vis migrate`）：[`../vi/nang-cap-0.53-len-0.54.md`](../vi/nang-cap-0.53-len-0.54.md)。上一版 `0.52` → `v0.53.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.52-len-0.53.md`](../vi/nang-cap-0.52-len-0.53.md)。上一版 `0.51` → `v0.52.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.51-len-0.52.md`](../vi/nang-cap-0.51-len-0.52.md)。上一版 `0.50` → `v0.51.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.50-len-0.51.md`](../vi/nang-cap-0.50-len-0.51.md)。上一版 `0.49` → `v0.50.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.49-len-0.50.md`](../vi/nang-cap-0.49-len-0.50.md)。上一版 `0.48` → `v0.49.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.48-len-0.49.md`](../vi/nang-cap-0.48-len-0.49.md)。上一版 `0.47` → `v0.48.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.47-len-0.48.md`](../vi/nang-cap-0.47-len-0.48.md)。上一版 `0.46` → `v0.47.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.46-len-0.47.md`](../vi/nang-cap-0.46-len-0.47.md)。上一版 `0.45` → `v0.46.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.45-len-0.46.md`](../vi/nang-cap-0.45-len-0.46.md)。上一版 `0.44` → `v0.45.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.44-len-0.45.md`](../vi/nang-cap-0.44-len-0.45.md)。上一版 `0.43` → `v0.44.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.43-len-0.44.md`](../vi/nang-cap-0.43-len-0.44.md)。上一版 `0.42` → `v0.43.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.42-len-0.43.md`](../vi/nang-cap-0.42-len-0.43.md)。上一版 `0.41` → `v0.42.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.41-len-0.42.md`](../vi/nang-cap-0.41-len-0.42.md)。上一版 `0.40` → `v0.41.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.40-len-0.41.md`](../vi/nang-cap-0.40-len-0.41.md)。上一版 `0.39` → `v0.40.0`（2026-12-26，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.39-len-0.40.md`](../vi/nang-cap-0.39-len-0.40.md)。上一版 `0.38` → `v0.39.0`（2026-12-25，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.38-len-0.39.md`](../vi/nang-cap-0.38-len-0.39.md)。上一版 `0.37` → `v0.38.0`（2026-12-25，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.37-len-0.38.md`](../vi/nang-cap-0.37-len-0.38.md)。上一版 `0.36` → `v0.37.0`（2026-12-25，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.36-len-0.37.md`](../vi/nang-cap-0.36-len-0.37.md)。上一版 `0.35` → `v0.36.0`（2026-12-25，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.35-len-0.36.md`](../vi/nang-cap-0.35-len-0.36.md)。上一版 `0.34` → `v0.35.0`（2026-12-25，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.34-len-0.35.md`](../vi/nang-cap-0.34-len-0.35.md)。上一版 `0.33` → `v0.34.0`（2026-12-25，越南语，无 `vis migrate`）：[`../vi/nang-cap-0.33-len-0.34.md`](../vi/nang-cap-0.33-len-0.34.md)。上一版 `0.32` → `v0.33.0`：[`../vi/nang-cap-0.32-len-0.33.md`](../vi/nang-cap-0.32-len-0.33.md)。`0.31` → `v0.32.0`：[`../vi/nang-cap-0.31-len-0.32.md`](../vi/nang-cap-0.31-len-0.32.md)。`0.30` → `v0.31.0`：[`../vi/nang-cap-0.30-len-0.31.md`](../vi/nang-cap-0.30-len-0.31.md)。`0.29` → `v0.30.0`：[`../vi/nang-cap-0.29-len-0.30.md`](../vi/nang-cap-0.29-len-0.30.md)。`0.28` → `v0.29.0`：[`../vi/nang-cap-0.28-len-0.29.md`](../vi/nang-cap-0.28-len-0.29.md)。`0.27` → `v0.28.0`：[`../vi/nang-cap-0.27-len-0.28.md`](../vi/nang-cap-0.27-len-0.28.md)。`0.26` → `v0.27.0`：[`../vi/nang-cap-0.26-len-0.27.md`](../vi/nang-cap-0.26-len-0.27.md)。`0.25` → `v0.26.0`：[`../vi/nang-cap-0.25-len-0.26.md`](../vi/nang-cap-0.25-len-0.26.md)。`0.24` → `v0.25.0`：[`../vi/nang-cap-0.24-len-0.25.md`](../vi/nang-cap-0.24-len-0.25.md)。`0.23` → `v0.24.0`：[`../vi/nang-cap-0.23-len-0.24.md`](../vi/nang-cap-0.23-len-0.24.md)。`0.22` → `v0.23.0`：[`../vi/nang-cap-0.22-len-0.23.md`](../vi/nang-cap-0.22-len-0.23.md)。`0.21` → `v0.22.0`：[`../vi/nang-cap-0.21-len-0.22.md`](../vi/nang-cap-0.21-len-0.22.md)。`0.20` → `v0.21.0`：[`../vi/nang-cap-0.20-len-0.21.md`](../vi/nang-cap-0.20-len-0.21.md)。`0.19` → `v0.20.0`：[`../vi/nang-cap-0.19-len-0.20.md`](../vi/nang-cap-0.19-len-0.20.md)。`0.18` → `v0.19.0`：[`../vi/nang-cap-0.18-len-0.19.md`](../vi/nang-cap-0.18-len-0.19.md)。`0.17` → `v0.18.0`：[`../vi/nang-cap-0.17-len-0.18.md`](../vi/nang-cap-0.17-len-0.18.md)。历史 `0.16` → `v0.17.0`：[`../vi/nang-cap-0.16-len-0.17.md`](../vi/nang-cap-0.16-len-0.17.md)。历史 `0.15` → `v0.16.0`：[`../vi/nang-cap-0.15-len-0.16.md`](../vi/nang-cap-0.15-len-0.16.md)。历史 `0.14` → `v0.15.0`：[`../vi/nang-cap-0.14-len-0.15.md`](../vi/nang-cap-0.14-len-0.15.md)。历史 `0.13` → `v0.14.0`：[`../vi/nang-cap-0.13-len-0.14.md`](../vi/nang-cap-0.13-len-0.14.md)。
- 可通过[浏览器 Playground](https://viscript.vifast.org/zh/playground) 在无需本地安装的情况下以 WebAssembly 方式运行 ViScript。
- 完整文档目录（以越南语为正本）见 [`../README.md`](../README.md)。
