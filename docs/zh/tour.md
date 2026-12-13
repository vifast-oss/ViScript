<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 语法导览

[Tiếng Việt](../README.md) | [English](../en/tour.md) | [日本語](../ja/tour.md) | **简体中文** | [한국어](../ko/tour.md)

`v0.5.0` 快速导览。以下每个片段都可通过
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
        Err("cannot divide by 0")
    else:
        Ok(a / b)

match divide(10, 2):
    Ok(v): print(v)
    Err(e): print("error: {e}")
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
        "{self.name} scored {self.score}"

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

## 带声调符号的标识符

ViScript 标识符可以包含越南语声调符号，因此名称的写法
就是你思考它的样子：

```vis
let tên = "Việt"
print("Xin chào, {tên}!")
```
