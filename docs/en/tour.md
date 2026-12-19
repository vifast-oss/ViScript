<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Syntax tour

[Tiếng Việt](../vi/guide/tour.md) · **English** · [日本語](../ja/tour.md) · [简体中文](../zh/tour.md) · [한국어](../ko/tour.md)

A whistle-stop tour of `v0.12.0`. Every snippet below type-checks with
`vis check`.

## Variables and functions

`let` is immutable, `var` is mutable. The last expression of a function body
is its return value:

```vis
fn square(x: int) -> int:
    x * x

print(square(7))
```

## Option and Result

Absence and failure are values, not `null` or exceptions:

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

## Units in types

Sizes and durations are part of the type system — adding across kinds is a
type error, adding across units of the same kind converts automatically:

```vis
print(1kb + 1kib)
print(2h + 30m)
```

## Records, enums, match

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

`match` must be exhaustive; guarded arms do not count as covering, so add a
`_` arm when needed.

## Traits, impl, generic bounds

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

## Pipe, membership, slicing

The multi-argument pipe feeds a value into any argument position with `_`:

```vis
let xs = [1, 2, 3, 4]
print(xs.map(x => x * 2).filter(x => x > 4))
print(3 in xs)
print(xs[1..3])
```

## Concurrency: spawn / chan / async

Lightweight cooperative tasks use `spawn` with `async` functions and `await` the results:

```vis
async fn step(n: int) -> int:
    n * 10

fn main():
    let t1 = spawn step(1)
    let t2 = spawn step(2)
    print(await t1 + await t2)
```

Channels (`chan[T](n)` with a capacity) follow the same cooperative model. Programs are compiled to
the ViScript bytecode VM natively, or to WebAssembly for the browser
playground (without filesystem/network/process capabilities).

## Reference cells and deferred cleanup (`main`, unreleased 0.13.0)

On `main` (`0.13.0` not yet released), `ref[T]` is a real heap cell (no longer the old
identity `ref(expr)`) and `weak[T]` is its weak handle:

```vis
fn main():
    let r = ref(1)
    r.set(2)
    print(r.get())              // 2
    let w = r.weak()
    print(w.upgrade() != None)  // true
```

`defer <expression>` is a soft statement keyword: it snapshots variables at the point of
the statement and runs LIFO when leaving the lexical scope (`return`/`break`/`continue`/`?`
included; trap/`panic`/cancelled tasks do not run `defer`):

```vis
fn main():
    defer print("cleanup")
    print("body")
```

## Capabilities for env and terminal (`main`, unreleased 0.13.0)

On `main` (`0.13.0` not yet released), `cap[Env]` and `cap[Term]` are enforced under strict
caps. Use `@ "NAME"` to allow one variable (multiple parameters form an allowlist) or leave
`cap[Env]` bare/`@ "*"` for every variable; `cap[Term]` covers `std/term.*` and interactive
`std/io` functions such as `io.read_line`:

```vis
use std/env
use std/term

fn main(e: cap[Env] @ "HOME", t: cap[Term]):
    print(env.get_or("HOME", ""))
    print(term.width("hi"))
```

Missing a required cap traps with `VS0604` (the message names the variable, never its value);
`env.parse`, `print`, `io.eprint`, and `std/log` need no `cap[Term]`.

## Identifiers with diacritics

ViScript identifiers may contain Vietnamese diacritics, so names read the way
you think them:

```vis
let tên = "Việt"
print("Xin chào, {tên}!")
```
