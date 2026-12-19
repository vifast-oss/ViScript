<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 문법 투어

[베트남어 문서](../README.md) · [English](../en/tour.md) · [日本語](../ja/tour.md) · [简体中文](../zh/tour.md) · **한국어**

`v0.12.0`에 대한 간략 투어입니다. 아래 모든 스니펫은
`vis check`로 타입 검사를 통과합니다.

## 변수와 함수

`let`은 불변이고, `var`은 가변입니다. 함수 본문의 마지막 식이
그 반환값입니다:

```vis
fn square(x: int) -> int:
    x * x

print(square(7))
```

## Option과 Result

없음과 실패는 `null`이나 예외가 아닌 값입니다:

```vis
fn divide(a: int, b: int) -> Result[int, str]:
    if b == 0:
        Err("0으로 나눌 수 없습니다")
    else:
        Ok(a / b)

match divide(10, 2):
    Ok(v): print(v)
    Err(e): print("오류: {e}")
```

## 타입에서의 단위

크기와 지속 시간은 타입 시스템의 일부입니다 — 종류가 다른 것을 더하면
타입 오류가 되고, 같은 종류의 단위를 더하면 자동으로 변환됩니다:

```vis
print(1kb + 1kib)
print(2h + 30m)
```

## 레코드, 열거형, match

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

`match`는 완전해야 하며, 가드가 붙은 arm은 커버하는 것으로 치지 않으므로,
필요하면 `_` arm을 추가하세요.

## 트레이트, impl, 제네릭 경계

```vis
trait Describe:
    fn describe(self) -> str

type Student:
    name: str
    score: int

impl Describe for Student:
    fn describe(self) -> str:
        "{self.name}의 점수는 {self.score}점"

let s: Student = {name: "An", score: 9}
print(s.describe())
fn first[T: Describe](items: list[T]) -> str:
    items[0].describe()
```

## 파이프, 멤버십, 슬라이싱

다중 인수 파이프는 `_`를 이용해 모든 인수 위치에 값을 전달합니다:

```vis
let xs = [1, 2, 3, 4]
print(xs.map(x => x * 2).filter(x => x > 4))
print(3 in xs)
print(xs[1..3])
```

## 동시성: spawn / chan / async

가벼운 협조적 작업은 `async` 함수와 함께 `spawn`을 사용하고, 결과는 `await`합니다:

```vis
async fn step(n: int) -> int:
    n * 10

fn main():
    let t1 = spawn step(1)
    let t2 = spawn step(2)
    print(await t1 + await t2)
```

채널(`chan[T](n)`에 용량을 지정하는 방식)도 같은 협조 모델을 따릅니다. 프로그램은
ViScript 바이트코드 VM으로 네이티브하게 컴파일되며, 브라우저
플레이그라운드용으로는 WebAssembly로 컴파일됩니다(파일 시스템/네트워크/프로세스 기능 없음).

## 참조 셀과 지연 정리(`main`, 미출시 0.13.0)

`main`(`0.13.0`은 아직 미출시)에서 `ref[T]`는 실제 힙 셀이며(이전 identity `ref(expr)`는 제거됨),
`weak[T]`는 그 약한 참조입니다:

```vis
fn main():
    let r = ref(1)
    r.set(2)
    print(r.get())              // 2
    let w = r.weak()
    print(w.upgrade() != None)  // true
```

`defer <표현식>`은 문장 시작의 소프트 키워드로, 그 시점의 변수를 스냅샷하고 어휘 범위를 벗어날 때
LIFO로 실행합니다(`return`/`break`/`continue`/`?` 포함; trap/`panic`/취소된 태스크에서는 실행되지 않음):

```vis
fn main():
    defer print("cleanup")
    print("body")
```

## 환경 변수와 터미널 capability(`main`, 미출시 0.13.0)

`main`(`0.13.0`은 아직 미출시)에서는 엄격 capability 모드에서 `cap[Env]`와 `cap[Term]`이 강제됩니다.
`@ "NAME"`으로 특정 변수 하나를 허용하고(여러 매개변수는 허용 목록), 맨 이름 또는 `@ "*"`로 모든
변수를 허용합니다. `cap[Term]`은 `std/term.*`와 `io.read_line` 같은 대화형 `std/io` 함수를 포괄합니다:

```vis
use std/env
use std/term

fn main(e: cap[Env] @ "HOME", t: cap[Term]):
    print(env.get_or("HOME", ""))
    print(term.width("hi"))
```

필요한 cap이 없으면 `VS0604`로 trap합니다(메시지는 변수 이름만 표시하고 값을 출력하지 않음).
`env.parse`, `print`, `io.eprint`, `std/log`는 `cap[Term]`이 필요하지 않습니다.

## 성조 부호가 있는 식별자

ViScript 식별자는 베트남어 성조 부호를 포함할 수 있으므로, 이름을 생각하는 그대로
읽을 수 있습니다:

```vis
let tên = "Việt"
print("Xin chào, {tên}!")
```
