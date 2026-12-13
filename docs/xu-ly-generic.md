<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý generic thực hành

Generic cho phép viết hàm/kiểu dùng chung mà vẫn giữ kiểu cụ thể tại điểm gọi. Trang này chốt
generic hàm, record/enum generic, method, lồng/đảo tham số và các **giới hạn thật** (bound chưa
enforce, `derives` generic chưa hỗ trợ, đệ quy kiểu generic). Phần cơ bản xem
[`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md) §6; trait xem [`xu-ly-trait.md`](xu-ly-trait.md).

## 1. Hàm generic: suy luận và gọi tường minh

- `fn id[T](x: T) -> T` nhận mọi kiểu; gọi `id(41)` để **suy luận**, hoặc `id[int](41)`.
- Suy luận **có** chặn lẫn kiểu: `cong(1, "a")` là `VS0412`.
- Gọi tường minh `id[int]("a")` **không ép** đối số — vẫn chạy. Muốn chặn phải chú thích đích.

```python
fn id[T](x: T) -> T:
    x

fn main():
    print(id[int](41))
    print(id("hi"))
    print(id(41))
```

## 2. Record generic, nhiều tham số

Khai `type Pair[A, B]:` rồi dựng `Pair[A, B](x: …, y: …)`; có thể gọi tường minh
`Pair[int, str](...)` hoặc để suy từ đối số.

```python
type Pair[A, B]:
    x: A
    y: B

fn pair[A, B](a: A, b: B) -> Pair[A, B]:
    Pair[A, B](x: a, y: b)

fn main():
    let p = pair(1, "a")
    print(p.x)
    print(p.y)
    print(pair[int, str](2, "b").x)
```

## 3. Method trên record generic

Khai `impl Hop[T]:` — đây là dạng chuẩn, dùng được `T` trong tham số/kiểu trả. Dạng trần
`impl Hop:` vẫn dispatch nhưng **không gọi tên được `T`**. Hai impl chuyên biệt cùng tên method
sẽ va `VS0302`/`VS0403`.

```python
type Hop[T]:
    gia_tri: T

impl Hop[T]:
    fn lay(self) -> T:
        self.gia_tri

    fn doi(self, v: T) -> Hop[T]:
        Hop[T](gia_tri: v)

fn main():
    let h = Hop[int](gia_tri: 8)
    print(h.lay())
    print(h.doi(9).gia_tri)
    print(Hop[str](gia_tri: "a").lay())
```

## 4. Enum generic và `match` vét cạn

Enum generic khai như enum thường: `enum Hop[T]: Some(v: T) / Khong`. `match` vẫn bắt buộc
phủ hết nhánh (`VS0402` nếu thiếu). Variant **rỗng** không mang `T` nên phải chú thích đích:
`let e: Hop[str] = Hop.Khong`; không viết `Hop[int].Some(3)`.

```python
enum Hop[T]:
    Some(v: T)
    Khong

fn lay[T](h: Hop[T]) -> T:
    match h:
        Some(v): v
        Khong: panic("trống")

fn mo_ta[T](h: Hop[T]) -> str:
    match h:
        Some(v): "có"
        Khong: "trống"

fn main():
    print(lay(Some(42)))
    let e: Hop[str] = Hop.Khong
    print(mo_ta(e))
    print(mo_ta(Some("x")))
```

## 5. Lồng nhau và đảo tham số

`Hop[Hop[str]]` chạy bình thường. Hàm đảo tham số `swap[A, B] -> Pair[B, A]` dựa trên thay
tham số **theo vị trí** (ST-596) — đúng cả khi hai tham số khác nhau.

```python
type Pair[A, B]:
    x: A
    y: B

type Hop[T]:
    gia_tri: T

fn swap[A, B](p: Pair[A, B]) -> Pair[B, A]:
    Pair[B, A](x: p.y, y: p.x)

fn main():
    let q = swap(Pair[int, str](x: 1, y: "a"))
    print(q.x)
    print(q.y)
    let n = Hop[Hop[str]](gia_tri: Hop[str](gia_tri: "sâu"))
    print(n.gia_tri.gia_tri)
```

## 6. Đệ quy: hàm được, kiểu thì chưa

Hàm generic đệ quy chạy tốt (`lap[T]`). **Đệ quy kiểu** kiểu `type Node[T]: next: Node[T]?`
hiện **chưa hỗ trợ**: dựng nút là `VS0412` dù đã chú thích, trong khi bản không generic cùng
mẫu chạy được. Thiết kế danh sách/cây generic bằng list/map hoặc bản không generic.

```python
fn lap[T](x: T, n: int) -> T:
    if n <= 1:
        x
    else:
        lap(x, n - 1)

fn main():
    print(lap("a", 3))
    print(lap(7, 2))
```

## 7. Bound, `derives` và bảng giới hạn

| Việc | Hiện trạng |
|---|---|
| `fn f[T: Trait](x: T)` | **Đã enforce tại điểm gọi** (`ST-810`): kiểu cụ thể không impl ⇒ `VS0412`; gọi method ngoài bound ⇒ `VS0403` |
| `derives Json`/`Show` trên generic | Chưa hỗ trợ (`VS0403`); dùng record cụ thể hoặc impl tay |
| Variadic generic `...xs: T` | Không có (`VS0412`); nhận `list[T]` |
| Gọi tường minh `f[int](x)` | **Không ép** kiểu đối số; chú thích đích mới chặn |
| Đệ quy kiểu generic | Chưa hỗ trợ (`Node[T]?` ⇒ `VS0412`) |
| Enum generic variant rỗng | Phải chú thích `let e: Hop[str] = Hop.Khong` |
| Đa hình động | Dùng `dyn Trait` (xem [`xu-ly-trait.md`](xu-ly-trait.md)) |

Bẫy thường gặp:

- **Bound chỉ để đọc/parse** — đừng tin nó chặn kiểu; tự kiểm trong thân hoặc dùng `dyn`.
- **`f[int]("a")` vẫn chạy** — generic không phải ép kiểu; chú thích biến/đối số nếu cần.
- **`derives` trên generic là `VS0403`** — kể cả `Show`; viết impl tay.
- **Variant rỗng không suy được `T`** — chú thích đích, đừng gọi `Hop[int].Some`.
- **Đệ quy kiểu generic hỏng** — chỉ đệ quy **hàm** là an toàn.
- **Hai impl chuyên biệt cùng method** — `VS0302`/`VS0403`; gộp hoặc đổi tên.
- **Không có variadic generic** — dùng `list[T]` và kiểm phần tử.
