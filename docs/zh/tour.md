<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 语法导览

[越南语文档](../README.md) · [English](../en/tour.md) · [日本語](../ja/tour.md) · **简体中文** · [한국어](../ko/tour.md)

`v0.12.0` 快速导览。以下每个片段都可通过
`vis check` 类型检查。

## 变量与函数

`let` 不可变，`var` 可变。函数体的最后一个表达式
就是其返回值：

```vis
fn square(x: int) -> int:
    x * x

print(square(7))
```

## Option 与 Result

缺失与失败是值，而不是 `null` 或异常：

```vis
fn divide(a: int, b: int) -> Result[int, str]:
    if b == 0:
        Err("不能除以 0")
    else:
        Ok(a / b)

match divide(10, 2):
    Ok(v): print(v)
    Err(e): print("错误：{e}")
```

## 类型中的单位

大小与时长是类型系统的一部分——跨种类相加是
类型错误，同一种类内跨单位相加会自动换算：

```vis
print(1kb + 1kib)
print(2h + 30m)
```

## 记录、枚举、match

```vis
enum Shape:
    Circle(r: float)
    Rect(w: float, h: float)
    Empty

fn area(s: Shape) -> float:
    match s:
        Circle(r): 3.14 * r * r
        Rect(w, h): w * h
        Empty: 0.0

print(area(Circle(2.0)))
print(area(Shape.Empty))
```

`match` 必须穷尽所有分支；带守卫的分支不计为覆盖，
因此需要时请添加一个 `_` 分支。

## Trait、impl、泛型界限

```vis
trait Describe:
    fn describe(self) -> str

type Student:
    name: str
    score: int

impl Describe for Student:
    fn describe(self) -> str:
        "{self.name} 得了 {self.score} 分"

let s: Student = {name: "An", score: 9}
print(s.describe())
fn first[T: Describe](items: list[T]) -> str:
    items[0].describe()
```

## 管道、成员判断、切片

多参数管道使用 `_` 将值传入任意参数位置：

```vis
let xs = [1, 2, 3, 4]
print(xs.map(x => x * 2).filter(x => x > 4))
print(3 in xs)
print(xs[1..3])
```

## 并发：spawn / chan / async

轻量级协作任务使用 `spawn` 调用 `async` 函数，
并用 `await` 等待其结果：

```vis
async fn step(n: int) -> int:
    n * 10

fn main():
    let t1 = spawn step(1)
    let t2 = spawn step(2)
    print(await t1 + await t2)
```

通道（`chan[T](n)`，带容量）遵循相同的协作模型。程序可原生编译到
ViScript 字节码 VM，或编译为 WebAssembly 以用于浏览器
playground（不带文件系统/网络/进程能力）。

## 引用单元与延迟清理（`main`，未发布的 0.13.0）

在 `main` 上（`0.13.0` 尚未发布），`ref[T]` 是真正的堆单元（不再是旧的 identity `ref(expr)`），
`weak[T]` 是其弱引用：

```vis
fn main():
    let r = ref(1)
    r.set(2)
    print(r.get())              // 2
    let w = r.weak()
    print(w.upgrade() != None)  // true
```

`defer <表达式>` 是语句头部的软关键字：在遇到时快照变量，并在离开词法作用域时按 LIFO 执行
（含 `return`/`break`/`continue`/`?`；trap/`panic`/被取消的任务不会执行 `defer`）：

```vis
fn main():
    defer print("cleanup")
    print("body")
```

## 环境变量与终端能力（`main`，未发布的 0.13.0）

在 `main` 上（`0.13.0` 尚未发布），严格能力模式下会强制实施 `cap[Env]` 和 `cap[Term]`。
用 `@ "NAME"` 仅允许某个变量（多个参数组成允许列表），裸写或 `@ "*"` 允许所有变量；
`cap[Term]` 覆盖 `std/term.*` 以及 `io.read_line` 等交互式 `std/io` 函数：

```vis
use std/env
use std/term

fn main(e: cap[Env] @ "HOME", t: cap[Term]):
    print(env.get_or("HOME", ""))
    print(term.width("hi"))
```

缺少所需能力会以 `VS0604` trap（消息只列变量名，不输出其值）；
`env.parse`、`print`、`io.eprint` 和 `std/log` 不需要 `cap[Term]`。

## 带声调符号的标识符

ViScript 标识符可以包含越南语声调符号，因此名称的写法
就是你思考它的样子：

```vis
let tên = "Việt"
print("Xin chào, {tên}!")
```
