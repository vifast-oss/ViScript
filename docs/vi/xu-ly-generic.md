<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Generic trong ViScript: hướng dẫn thực hành

## Mục tiêu

Tài liệu này trình bày cơ chế generic trong ViScript v0.12.0 theo hướng thực hành: cách khai báo hàm và kiểu có tham số kiểu, cách hệ thống suy luận kiểu tại điểm gọi, cách ràng buộc và dẫn xuất phương thức (`derives`) tương tác với kiểu generic, cũng như các trường hợp biên cần lưu ý khi viết chương trình.

## Phạm vi

Tài liệu bao gồm:

- hàm generic, tham số kiểu tường minh và suy luận kiểu;
- `record`/`enum` generic, phương thức trên kiểu generic;
- lồng kiểu generic và hoán vị tham số kiểu;
- đệ quy hàm generic và đệ quy kiểu generic;
- ràng buộc trait, `derives` trên kiểu generic, và các giới hạn hiện hành.

Tài liệu không trình bày lại cú pháp kiểu và `match` cơ bản; phần đó xem [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md). Cơ chế trait và `dyn Trait` xem [`xu-ly-trait.md`](xu-ly-trait.md).

## Khai báo generic và suy luận kiểu

### Hàm generic

Một hàm generic khai báo tham số kiểu trong cặp ngoặc vuông, ví dụ `fn id[T](x: T) -> T`. Khi gọi hàm, người dùng có thể để trình biên dịch suy luận tham số kiểu từ đối số (`id(41)`) hoặc chỉ định tường minh (`id[int](../41)`).

Suy luận kiểu có kiểm tra tính nhất quán giữa các đối số: lời gọi làm lộ hai kiểu cụ thể không tương thích cho cùng một tham số kiểu sẽ bị từ chối (chẳng hạn lỗi `VS0412` cho trường hợp kiểu đối số không khớp ràng buộc/suy luận). Cần phân biệt giữa *chỉ định tham số kiểu* và *ép kiểu đối số*: với hàm thường, lời gọi tường minh như `id[int](../"a")` không tự động ép đối số về `int`; nếu cần chặn, phải dùng chú thích kiểu tại đích nhận hoặc tại vị trí đối số.

### Kiểu generic: `record` và `enum`

`record` generic khai báo danh sách tham số kiểu sau tên kiểu, ví dụ `type Pair[A, B]`. Giá trị có thể được khởi tạo bằng cách chỉ định tường minh (`Pair[int, str](../...)`) hoặc để suy luận từ các trường.

`enum` generic khai báo tương tự, ví dụ `enum Hop[T]: Some(v: T) / Khong`. Biểu thức `match` trên `enum` vẫn phải vét cạn toàn bộ nhánh; thiếu nhánh sẽ bị chẩn đoán `VS0402`. Một biến thể rỗng không mang giá trị của `T`, do đó không cung cấp đủ thông tin để suy luận tham số kiểu; trong trường hợp này cần chú thích kiểu đích, ví dụ `let e: Hop[str] = Hop.Khong`. Cú pháp gắn tham số kiểu vào tên biến thể như `Hop[int].Some(3)` không phải là dạng được dùng.

### Phương thức trên kiểu generic

Với `record` generic, dạng khai báo chuẩn là `impl Hop[T]:`, cho phép dùng `T` trong chữ ký phương thức (tham số và kiểu trả về). Dạng `impl Hop:` (không nêu tham số kiểu) vẫn có thể tham gia phân giải phương thức, nhưng thân triển khai không thể gọi tên `T`. Nếu hai triển khai chuyên biệt cho cùng một kiểu cơ sở định nghĩa cùng tên phương thức, chương trình bị từ chối với lỗi xung đột (ví dụ `VS0302`/`VS0403`).

### Lồng kiểu và hoán vị tham số

Kiểu generic có thể lồng nhau, ví dụ `Hop[Hop[str]]`. Khi viết hàm biến đổi cấu trúc có nhiều tham số kiểu, việc thay thế tham số kiểu được thực hiện theo vị trí. Do đó, một hàm như `swap[A, B](p: Pair[A, B]) -> Pair[B, A]` hoạt động đúng ngay cả khi `A` và `B` là hai kiểu khác nhau.

### Đệ quy

Hàm generic có thể gọi đệ quy bình thường. Kiểu generic đệ quy cũng được hỗ trợ: một trường như `next: Node[T]?` được chuẩn hoá về đúng thể hiện hóa của kiểu hiện tại sau khi thay `T`. Cơ chế bảng kiểu có chốt chặn để ngăn mở rộng vô hạn trong quá trình chuẩn hoá. Nhờ đó, các thao tác dựng nút, duyệt, `show()` và `eq()` trên cấu trúc đệ quy generic hoạt động nhất quán ở cả trình thông dịch và máy ảo. `enum` generic đệ quy (ví dụ cây có nhánh mang `Cay[T]`) cũng hoạt động theo nguyên tắc tương tự.

## Ràng buộc và derives

### Ràng buộc trait

Ràng buộc dạng `fn f[T: Trait](x: T)` được kiểm tra tại điểm gọi. Nếu kiểu cụ thể không triển khai trait yêu cầu, trình biên dịch báo lỗi `VS0412`. Nếu trong thân hàm generic gọi một phương thức không nằm trong ràng buộc đã khai báo, lỗi `VS0403` được phát sinh.

### Dẫn xuất phương thức (`derives`) trên kiểu generic

`derives Eq, Show, Json, Default, Ord, Hash` (ba derive sau trên `main`, `0.13.0` chưa phát hành, `ST-1388`) được hỗ trợ trên `type[T]` và `enum[T]` (cụ thể và generic). Các phương thức được sinh theo từng thể hiện hóa thực tế: chẳng hạn `Hop[int]` và `Hop[str]` có mô tả JSON riêng; `Hop.default[int]()`/`Hop.default[str]()` dựng mặc định theo instantiation. Với `Eq` (và `Ord`/`Hash`), việc kiểm tra phụ thuộc vào các trường sau khi đã thay tham số kiểu; vì vậy một khai báo generic như `Hop[T] derives Eq` có thể hợp lệ ở mức khai báo, nhưng thể hiện hóa `Hop[float]` bị từ chối (`VS0403`) khi tạo thể hiện hóa nếu kiểu thành phần không thỏa điều kiện (riêng `Default` chưa dò sâu trường là instantiation generic lồng). `Show`/`Eq` vẫn có thể được dùng trong thân hàm generic (ví dụ `fn mo_ta[T](h: Hop[T]) -> str: h.show()`); `Default`/`Ord`/`Hash` dùng được qua ràng buộc `[T: Default]`/`[T: Ord]`/`[T: Hash]`. Trait chuẩn `Default`/`Ord`/`Hash` cũng `impl` tay được và `impl` người dùng ưu tiên hơn derives; chưa có `#[default]`.

Với thao tác giải mã JSON tĩnh, có thể gọi tường minh `Hop.from_json[int](../j)`. Cũng có thể gọi `Hop.from_json(j)` khi chỉ có một thể hiện hóa phù hợp hoặc khi kiểu đích được suy ra rõ ràng từ ngữ cảnh.

### Hàm bậc cao trong thân hàm generic

Khi gặp tham số kiểu `T` chưa được cụ thể hóa trong ngữ cảnh hàm bậc cao, chú thích tham số của closure có thể không được giữ nguyên như mong đợi. Đây là một giới hạn có chủ đích của cơ chế hiện tại; cách xử lý thực dụng là tự kiểm tra tại điểm gọi hoặc để closure không chú thích tham số khi điều đó an toàn.

## Ví dụ thực hành

### Ví dụ 1: Hàm generic, suy luận và gọi tường minh

```python
fn id[T](x: T) -> T:
    x

fn main():
    print(id[int](41))
    print(id("hi"))
    print(id(41))
```

Ví dụ này minh họa cả hai cách gọi: chỉ định tham số kiểu và để hệ thống suy luận.

### Ví dụ 2: `record` generic nhiều tham số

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

### Ví dụ 3: Phương thức trên `record` generic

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

### Ví dụ 4: `enum` generic và `match` vét cạn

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

Ví dụ này cũng cho thấy biến thể rỗng cần chú thích kiểu đích để xác định thể hiện hóa.

### Ví dụ 5: Lồng kiểu và hoán vị tham số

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

### Ví dụ 6: Kiểu generic đệ quy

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

### Ví dụ 7: Hàm generic đệ quy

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

## Trường hợp biên và giới hạn

Bảng sau tóm lược các tình huống thường gặp trong v0.12.0.

| Chủ đề | Trạng thái hiện hành |
|---|---|
| `fn f[T: Trait](x: T)` | Đã kiểm tra tại điểm gọi: kiểu cụ thể không triển khai trait ⇒ `VS0412`; gọi phương thức ngoài ràng buộc ⇒ `VS0403`. |
| `derives Eq/Show/Json` trên kiểu generic | Được hỗ trợ, sinh theo thể hiện hóa thực tế; `Eq` từ chối thể hiện hóa chứa `float`/hàm; `Json` từ chối thể hiện hóa đệ quy hoặc chứa `cap`/`Task`. |
| Generic biến thiên độ dài (`...xs: T`) | Chưa hỗ trợ (`VS0412`); dùng `list[T]` thay thế. |
| Gọi tường minh `f[int](../x)` với hàm thường | Không ép kiểu đối số; cần chú thích đích nếu muốn ràng buộc chặt. Riêng `Type.from_json[T](../j)` dùng đối số kiểu để chọn thể hiện hóa. |
| Kiểu generic đệ quy | Được hỗ trợ (ví dụ `Node[T]?`, `enum` cây generic). |
| Biến thể rỗng của `enum` generic | Cần chú thích đích, ví dụ `let e: Hop[str] = Hop.Khong`. |
| Đa hình động | Dùng `dyn Trait` (xem tài liệu trait). |
| Hàm bậc cao trong thân hàm generic | Chú thích tham số closure có thể bị bỏ qua khi gặp `T` chưa cụ thể hóa; nên tự kiểm tra tại điểm gọi hoặc để closure không chú thích. |

Các điểm cần đặc biệt chú ý:

- **`derives Eq` với thể hiện hóa chứa `float`**: khai báo generic có thể hợp lệ, nhưng thể hiện hóa như `Hop[float]` bị từ chối (`VS0403`) khi sinh/kiểm tra `Eq`. Cần chọn kiểu thành phần phù hợp hoặc không dẫn xuất `Eq`.
- **`from_json` mơ hồ khi có nhiều thể hiện hóa**: khi không suy ra được thể hiện hóa đích, hãy truyền tham số kiểu tường minh như `Hop.from_json[int](../j)` hoặc chú thích kiểu đích.
- **`derives Json` với kiểu đệ quy**: mô tả JSON hữu hạn không biểu diễn được chu trình; nếu cần tuần tự hóa, hãy cắt đệ quy bằng cấu trúc khác (ví dụ `list[T]`) hoặc dùng kiểu không đệ quy.
- **Lời gọi `f[int](../"a")` vẫn có thể chạy**: tham số kiểu tường minh không đồng nghĩa với ép kiểu đối số ở hàm thường; cần chú thích biến/đối số khi muốn kiểm soát kiểu đầu vào.
- **Biến thể rỗng không suy ra được `T`**: phải chú thích kiểu đích; không dùng dạng gắn tham số kiểu vào biến thể rỗng.
- **Xung đột phương thức giữa các `impl` chuyên biệt**: hai triển khai cùng tên phương thức cho cùng kiểu cơ sở gây lỗi `VS0302`/`VS0403`; cần gộp hoặc đổi tên.
- **Không có generic biến thiên độ dài**: dùng `list[T]` và kiểm tra phần tử theo nhu cầu.

## Tham chiếu

- [Xử lý kiểu và `match`](xu-ly-kieu-va-match.md) — nền tảng về kiểu, `Option`/`Result`, và đối sánh mẫu.
- [Xử lý trait](xu-ly-trait.md) — ràng buộc trait, `impl Trait`, và `dyn Trait`.
- [Thư viện chuẩn](thu-vien-chuan.md) — các API chuẩn có thể kết hợp với kiểu generic trong chương trình thực tế.
