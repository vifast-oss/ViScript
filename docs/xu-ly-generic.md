<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý generic thực hành

Generic cho phép viết hàm/kiểu dùng chung mà vẫn giữ kiểu cụ thể tại điểm gọi. Trang này chốt
generic hàm, record/enum generic, method, lồng/đảo tham số, `derives` cho kiểu generic, đệ quy
kiểu generic và các giới hạn thật còn lại. Phần cơ bản xem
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

## 6. Đệ quy: hàm và kiểu generic

Hàm generic đệ quy chạy tốt (`lap[T]`). **Kiểu generic đệ quy** cũng chạy: trường
`next: Node[T]?` được chuẩn hoá về đúng instantiation `Node[int]` sau khi thay `T` (có chống
mở rộng vô hạn bằng placeholder trong bảng kiểu), nên dựng nút, duyệt, `show()` và `eq()` đều
sạch ở cả trình thông dịch lẫn VM. Enum generic đệ quy (`Cay[T]` có `Nut(l, r)`) hoạt động
tương tự.

```python
type Node[T] derives Eq, Show:
    val: T
    next: Node[T]?

fn cong(n: Node[int]) -> int:
    match n.next:
        Some(t): n.val + cong(t)
        None: n.val

fn main():
    let ds = Node[int](val: 1, next: Some(Node[int](val: 2, next: None)))
    print(cong(ds))
    print(ds.show())
```

Giới hạn còn lại: `derives Json` trên kiểu generic đệ quy bị chối khi instantiate (descriptor
JSON hữu hạn không biểu diễn chu trình); kiểu đệ quy không generic vẫn dùng `derives Eq/Show`.
Hàm generic đệ quy:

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

## 7. Bound, `derives` generic và bảng giới hạn

`derives Eq, Show, Json` **hỗ trợ trên `type[T]`/`enum[T]`** (`ST-871`). Phương thức được sinh
theo từng instantiation thật: `Hop[int]` và `Hop[str]` có descriptor JSON riêng, `Eq` kiểm
`float`/hàm theo trường đã thay thế (nên `Hop[T] derives Eq` sạch khi khai báo nhưng
`Hop[float]` bị `VS0403` khi instantiate). `Show`/`Eq` vẫn dùng được trong thân hàm generic
(`fn mo_ta[T](h: Hop[T]) -> str: h.show()`). Với `from_json` tĩnh: gọi tường minh
`Hop.from_json[int](j)`, hoặc gọi `Hop.from_json(j)` khi chỉ có một instantiation / kiểu đích
suy được từ ngữ cảnh.

| Việc | Hiện trạng |
|---|---|
| `fn f[T: Trait](x: T)` | **Đã enforce tại điểm gọi** (`ST-810`): kiểu cụ thể không impl ⇒ `VS0412`; gọi method ngoài bound ⇒ `VS0403` |
| `derives Eq/Show/Json` trên generic | **Đã hỗ trợ** (`ST-871`), sinh theo instantiation thật; `Eq` từ chối instantiation chứa `float`/hàm; `Json` từ chối instantiation đệ quy/`cap`/`Task` |
| Variadic generic `...xs: T` | Không có (`VS0412`); nhận `list[T]` |
| Gọi tường minh `f[int](x)` | **Không ép** kiểu đối số của hàm thường; chú thích đích mới chặn. Riêng `Type.from_json[T](j)` dùng đối số kiểu để chọn instantiation |
| Đệ quy kiểu generic | **Đã hỗ trợ** (`Node[T]?`, enum cây generic) |
| Enum generic variant rỗng | Phải chú thích `let e: Hop[str] = Hop.Khong` |
| Đa hình động | Dùng `dyn Trait` (xem [`xu-ly-trait.md`](xu-ly-trait.md)) |
| HOF trong thân generic | Chú thích tham số closure có thể được **carve** khi gặp `T` trần (`#237` đã đóng là giới hạn có lý do — tự kiểm ở điểm gọi hoặc để closure không chú thích) |

Bẫy thường gặp:

- **`Hop[float]` với `derives Eq`** — khai báo generic sạch nhưng instantiation `float` bị
  `VS0403`; dùng kiểu cụ thể không `Eq` hoặc bỏ `Eq`.
- **`Hop.from_json(j)` mơ hồ khi có nhiều instantiation** — truyền đối số kiểu
  `Hop.from_json[int](j)` hoặc chú thích đích để chọn bản.
- **`derives Json` với kiểu đệ quy** — descriptor hữu hạn; cắt đệ quy bằng `list[T]` hoặc bản
  không generic nếu cần JSON.
- **`f[int]("a")` vẫn chạy** — generic không phải ép kiểu; chú thích biến/đối số nếu cần.
- **Variant rỗng không suy được `T`** — chú thích đích, đừng gọi `Hop[int].Some`.
- **Hai impl chuyên biệt cùng method** — `VS0302`/`VS0403`; gộp hoặc đổi tên.
- **Không có variadic generic** — dùng `list[T]` và kiểm phần tử.
