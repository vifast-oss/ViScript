<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Syntax tour

[Tiếng Việt](../vi/guide/tour.md) · **English** · [日本語](../ja/tour.md) · [简体中文](../zh/tour.md) · [한국어](../ko/tour.md)

A whistle-stop tour of `v0.38.0`. Every snippet below type-checks with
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

## Reference cells and deferred cleanup (`v0.14.0`)

In `v0.14.0`, `ref[T]` is a real heap cell (no longer the old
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
included; since `ST-1416`, trap/`panic` also runs pending defers LIFO across blocks/calls,
keeping the original trap; `Pending` is suspension, not exit):

```vis
fn main():
    defer print("cleanup")
    print("body")
```

## Capabilities for env and terminal (`v0.14.0`)

In `v0.14.0`, `cap[Env]` and `cap[Term]` are enforced under strict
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

## IANA timezones and DST (`v0.14.0`)

In `v0.14.0`, `std/time` reads TZif data for two functions:
`time.zone_offset(ms, tz)` returns the offset in minutes and `time.format_rfc3339_zone(ms, tz)`
formats `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM` (UTC prints `+00:00`). `"UTC"`/`"utc"` always works;
missing tzdb (Windows/WASI) returns an `Err`; there are no first-class `datetime`/`instant`/`timezone` types yet:

```vis
use std/time

fn main():
    print(time.zone_offset(0, "UTC"))            // Ok(0)
    print(time.format_rfc3339_zone(0, "UTC"))    // Ok(1970-01-01T00:00:00.000+00:00)
```

## Lazy stream adapters (`v0.14.0`)

`stream[T]` grows from 8 to **20** core methods: besides the original ones it adds lazy
`flat_map`, `take_while`, `drop_while`, `enumerate`, `chain`, `zip` and consumers `fold`,
`any`, `all`, `find`, `last`, `nth`:

```vis
fn main():
    print([1, 2, 3].stream().flat_map(x => [x, x * 10]).collect())  // [1, 10, 2, 20, 3, 30]
    print([1, 2, 3, 4].stream().take_while(x => x < 3).collect())   // [1, 2]
    print([1, 2, 3].stream().fold(0, (a, x) => a + x))              // 6
```

`flat_map` accepts a callback returning either `list[U]` or `stream[U]` (nested streams are flattened lazily, `ST-1423`); there is no `Iterator[T]`
trait, `.lazy()`, or `for await` yet; `try_collect`/`try_for_each` on `stream[Result[T,E]]` stop at
the first `Err` (`ST-1415`), and `zip` does not over-pull when length is estimable (`ST-1409`).

## Derives `Default`, `Ord`, `Hash` (`v0.14.0`)

In `v0.14.0`, concrete and generic `type`/`enum` declarations accept
`derives Default, Ord, Hash` in addition to `Eq`, `Show`, `Json`:

```vis
type Diem derives Default, Ord, Hash:
    x: int
    y: str

fn main():
    let d: Diem = Diem.default()       // Diem(x: 0, y: )
    let a: Diem = {x: 1, y: "a"}
    let b: Diem = {x: 2, y: "a"}
    print(a.cmp(b))                    // -1
    print(a.hash() == a.hash())        // true
```

`T.default()`/`T.default[int]()` builds default values (enums pick the first constructible
variant; no `#[default]` attribute yet). `Ord` generates `cmp(self, other) -> int` (-1/0/1,
lexicographic by declaration order); `Hash` generates `hash(self) -> int` (FNV-1a 64-bit,
non-negative 63-bit result; sets/maps order-independent). `x.cmp(y)`/`x.hash()` and bounds
`[T: Ord]`/`[T: Hash]` work too, and user `impl` wins over derives. `float`/`fn` are rejected
for `Ord`/`Hash` with `VS0403` (`t0628`/`t0629`); `Default` errors use `t0630`/`t0631`.

## Identifiers with diacritics

ViScript identifiers may contain Vietnamese diacritics, so names read the way
you think them:

```vis
let tên = "Việt"
print("Xin chào, {tên}!")
```
