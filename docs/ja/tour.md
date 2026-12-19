<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 構文ツアー

[ベトナム語ドキュメント](../README.md) · [English](../en/tour.md) · **日本語** · [简体中文](../zh/tour.md) · [한국어](../ko/tour.md)

`v0.12.0`の超特急ツアーです。以下のすべてのスニペットは`vis check`を通ります。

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

## 参照セルと遅延クリーンアップ（`main`・未リリース 0.13.0）

`main`（`0.13.0` は未リリース）では `ref[T]` が実体のヒープセルになり（旧 identity の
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
抜けるとき LIFO で実行します（`return`/`break`/`continue`/`?` を含む。trap/`panic`/キャンセルされた
タスクでは実行されません）:

```vis
fn main():
    defer print("cleanup")
    print("body")
```

## 環境変数と端末のケーパビリティ（`main`・未リリース 0.13.0）

`main`（`0.13.0` は未リリース）では strict caps 下で `cap[Env]`/`cap[Term]` が強制されます。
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

## ダイアクリティカル付き識別子

ViScriptの識別子にはベトナム語ダイアクリティクスを含められます。名前は考えた通りに読めます:

```vis
let tên = "Việt"
print("Xin chào, {tên}!")
```
