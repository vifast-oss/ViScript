<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 문법 투어

[베트남어 문서](../README.md) · [English](../en/tour.md) · [日本語](../ja/tour.md) · [简体中文](../zh/tour.md) · **한국어**

`v0.43.0`에 대한 간략 투어입니다. 아래 모든 스니펫은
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

## 참조 셀과 지연 정리(`v0.14.0`)

`v0.14.0`에서 `ref[T]`는 실제 힙 셀이며(이전 identity `ref(expr)`는 제거됨),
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
LIFO로 실행합니다(`return`/`break`/`continue`/`?` 포함; `ST-1416`부터 trap/`panic`에서도 대기 중인 `defer`를
블록/호출을 넘어 LIFO로 실행하며 원래 trap을 유지합니다; `Pending`은 종료가 아닌 일시 중단입니다):

```vis
fn main():
    defer print("cleanup")
    print("body")
```

## 환경 변수와 터미널 capability(`v0.14.0`)

`v0.14.0`에서는 엄격 capability 모드에서 `cap[Env]`와 `cap[Term]`이 강제됩니다.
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

## IANA 시간대와 DST(`v0.14.0`)

`v0.14.0`의 `std/time`은 TZif 데이터를 읽어 `time.zone_offset(ms, tz)`로
분 단위 오프셋을 반환하고 `time.format_rfc3339_zone(ms, tz)`로 `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM`을
출력합니다(UTC는 `+00:00`). `"UTC"`/`"utc"`는 항상 동작하고, tzdb가 없는 Windows/WASI에서는 `Err`를
반환합니다. 아직 일등 시민 `datetime`/`instant`/`timezone` 타입은 없습니다:

```vis
use std/time

fn main():
    print(time.zone_offset(0, "UTC"))            // Ok(0)
    print(time.format_rfc3339_zone(0, "UTC"))    // Ok(1970-01-01T00:00:00.000+00:00)
```

## 지연 stream adapter(`v0.14.0`)

`stream[T]`은 8개에서 **20**개 핵심 메서드로 늘어납니다. 지연 `flat_map`, `take_while`,
`drop_while`, `enumerate`, `chain`, `zip`과 소비용 `fold`, `any`, `all`, `find`, `last`, `nth`가
추가됩니다:

```vis
fn main():
    print([1, 2, 3].stream().flat_map(x => [x, x * 10]).collect())  // [1, 10, 2, 20, 3, 30]
    print([1, 2, 3, 4].stream().take_while(x => x < 3).collect())   // [1, 2]
    print([1, 2, 3].stream().fold(0, (a, x) => a + x))              // 6
```

`flat_map` 콜백은 `list[U]` 또는 `stream[U]`를 반환할 수 있습니다(중첩 stream은 지연 평탄화, `ST-1423`). `Iterator[T]` trait, `.lazy()`,
`for await`는 아직 없지만, `stream[Result[T,E]]`의 `try_collect`/`try_for_each`는 첫 `Err`에서
멈춥니다(`ST-1415`). `zip`은 길이를 추정할 수 있으면 긴 쪽에서 더 끌지 않습니다(`ST-1409`).

## `Default`·`Ord`·`Hash` derives(`v0.14.0`)

`v0.14.0`에서 구체 및 generic `type`/`enum`은 `Eq`, `Show`, `Json`에 더해
`derives Default, Ord, Hash`를 지원합니다:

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

`T.default()`/`T.default[int]()`는 기본값을 만듭니다(enum은 생성 가능한 첫 variant 선택;
`#[default]` 없음). `Ord`는 `cmp(self, other) -> int`(-1/0/1, 선언 순서 사전순), `Hash`는
`hash(self) -> int`(FNV-1a 64-bit, 비음수 63-bit, set/map은 삽입 순서 무관)를 생성합니다. 범용
`x.cmp(y)`/`x.hash()`와 bound `[T: Ord]`/`[T: Hash]`도 쓸 수 있으며 사용자 `impl`이 우선합니다.
`float`/`fn`은 `Ord`/`Hash`에서 `VS0403`(`t0628`/`t0629`), `Default`는 `t0630`/`t0631`입니다.

## 성조 부호가 있는 식별자

ViScript 식별자는 베트남어 성조 부호를 포함할 수 있으므로, 이름을 생각하는 그대로
읽을 수 있습니다:

```vis
let tên = "Việt"
print("Xin chào, {tên}!")
```
