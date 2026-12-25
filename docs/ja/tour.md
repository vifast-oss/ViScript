<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 構文ツアー

[ベトナム語ドキュメント](../README.md) · [English](../en/tour.md) · **日本語** · [简体中文](../zh/tour.md) · [한국어](../ko/tour.md)

`v0.28.0`の超特急ツアーです。以下のすべてのスニペットは`vis check`を通ります。

## 変数と関数

`let`は不変、`var`は可変です。関数本体の最後の式が戻り値になります:

```vis
fn square(x: int) -> int:
    x * x

print(square(7))
```

## OptionとResult

欠如と失敗は値であり、`null`でも例外でもありません:

```vis
fn divide(a: int, b: int) -> Result[int, str]:
    if b == 0:
        Err("0で割れません")
    else:
        Ok(a / b)

match divide(10, 2):
    Ok(v): print(v)
    Err(e): print("エラー: {e}")
```

## 型の中の単位

容量と時間は型システムの一部です — 種類をまたぐ加算は型エラー、同じ種類の単位間は自動変換されます:

```vis
print(1kb + 1kib)
print(2h + 30m)
```

## レコード、enum、match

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

`match`は網羅的でなければなりません。条件付き分岐は網羅として数えられないため、必要なら`_`分岐を足してください。

## Trait、impl、ジェネリック制約

```vis
trait Describe:
    fn describe(self) -> str

type Student:
    name: str
    score: int

impl Describe for Student:
    fn describe(self) -> str:
        "{self.name} は {self.score} 点"

let s: Student = {name: "An", score: 9}
print(s.describe())
fn first[T: Describe](items: list[T]) -> str:
    items[0].describe()
```

## パイプ、メンバーシップ、スライス

複数引数パイプは`_`で任意の引数位置に値を流し込みます:

```vis
let xs = [1, 2, 3, 4]
print(xs.map(x => x * 2).filter(x => x > 4))
print(3 in xs)
print(xs[1..3])
```

## 並行処理: spawn / chan / async

軽量な協調タスクは`async`関数と`spawn`で作り、結果を`await`します:

```vis
async fn step(n: int) -> int:
    n * 10

fn main():
    let t1 = spawn step(1)
    let t2 = spawn step(2)
    print(await t1 + await t2)
```

チャンネル（容量を持つ`chan[T](n)`）も同じ協調モデルに従います。プログラムはネイティブではViScriptバイトコードVMに、
ブラウザのプレイグラウンドではWebAssemblyにコンパイルされます（ファイル／ネットワーク／プロセスのケーパビリティなし）。

## 参照セルと遅延クリーンアップ（`v0.14.0`）

`v0.14.0` では `ref[T]` が実体のヒープセルになり（旧 identity の
`ref(expr)` は廃止）、`weak[T]` はその弱参照です:

```vis
fn main():
    let r = ref(1)
    r.set(2)
    print(r.get())              // 2
    let w = r.weak()
    print(w.upgrade() != None)  // true
```

`defer <式>` は文頭のソフトキーワードで、変数をその時点でスナップショットし、字句スコープを
抜けるとき LIFO で実行します（`return`/`break`/`continue`/`?` を含む。`ST-1416` 以降、trap/`panic` でも
保留中の `defer` をブロック/呼び出しを越えて LIFO で実行し、元の trap を保持します。`Pending` は中断ではなく
一時停止です）:

```vis
fn main():
    defer print("cleanup")
    print("body")
```

## 環境変数と端末のケーパビリティ（`v0.14.0`）

`v0.14.0` では strict caps 下で `cap[Env]`/`cap[Term]` が強制されます。
`@ "NAME"` で 1 変数だけ許可（複数指定で許可リスト）、裸または `@ "*"` で全変数を許可します。
`cap[Term]` は `std/term.*` と `io.read_line` などの対話的 `std/io` 関数をカバーします:

```vis
use std/env
use std/term

fn main(e: cap[Env] @ "HOME", t: cap[Term]):
    print(env.get_or("HOME", ""))
    print(term.width("hi"))
```

必要な cap が欠けると `VS0604` で trap します（メッセージは変数名のみで値を出しません）。
`env.parse`、`print`、`io.eprint`、`std/log` は `cap[Term]` 不要です。

## IANA タイムゾーンと DST（`v0.14.0`）

`v0.14.0` の `std/time` は TZif データを読み、`time.zone_offset(ms, tz)` で
分単位のオフセットを返し、`time.format_rfc3339_zone(ms, tz)` で
`YYYY-MM-DDTHH:MM:SS.mmm±HH:MM` を出力します（UTC は `+00:00`）。`"UTC"`/`"utc"` は常に成功し、
tzdb がない Windows/WASI では `Err` になります。`datetime`/`instant`/`timezone` の一級型はまだありません:

```vis
use std/time

fn main():
    print(time.zone_offset(0, "UTC"))            // Ok(0)
    print(time.format_rfc3339_zone(0, "UTC"))    // Ok(1970-01-01T00:00:00.000+00:00)
```

## 遅延 stream adapter（`v0.14.0`）

`stream[T]` は 8 から **20** のコアメソッドに増えます。遅延 `flat_map`、`take_while`、
`drop_while`、`enumerate`、`chain`、`zip` と、消費用の `fold`、`any`、`all`、`find`、`last`、`nth`
が加わります:

```vis
fn main():
    print([1, 2, 3].stream().flat_map(x => [x, x * 10]).collect())  // [1, 10, 2, 20, 3, 30]
    print([1, 2, 3, 4].stream().take_while(x => x < 3).collect())   // [1, 2]
    print([1, 2, 3].stream().fold(0, (a, x) => a + x))              // 6
```

`flat_map` のコールバックは `list[U]` または `stream[U]` を返せます（ネスト stream は遅延フラット化、`ST-1423`）。`Iterator[T]` trait、`.lazy()`、
`for await` はまだありませんが、`stream[Result[T,E]]` の `try_collect`/`try_for_each` は最初の `Err`
で停止します（`ST-1415`）。`zip` は長さが推定できる場合に余分に引きません（`ST-1409`）。

## `Default`・`Ord`・`Hash` の derives（`v0.14.0`）

`v0.14.0` では、具象および generic の `type`/`enum` が `Eq`・`Show`・`Json` に加えて
`derives Default, Ord, Hash` を受け付けます:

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

`T.default()`/`T.default[int]()` は既定値を生成します（enum は構築可能な最初の variant、`#[default]` は未対応）。
`Ord` は `cmp(self, other) -> int`（-1/0/1、宣言順の辞書式）、`Hash` は `hash(self) -> int`
（FNV-1a 64-bit、非負 63-bit、set/map は順序非依存）を生成します。`x.cmp(y)`/`x.hash()` と
bound `[T: Ord]`/`[T: Hash]` も利用でき、ユーザー `impl` が優先されます。`float`/`fn` は `Ord`/`Hash` で
`VS0403`（`t0628`/`t0629`）、`Default` は `t0630`/`t0631` です。

## ダイアクリティカル付き識別子

ViScriptの識別子にはベトナム語ダイアクリティクスを含められます。名前は考えた通りに読めます:

```vis
let tên = "Việt"
print("Xin chào, {tên}!")
```
