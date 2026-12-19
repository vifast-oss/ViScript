<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý kiểu và so khớp mẫu trong ViScript

## Mục tiêu

Tài liệu này trình bày một cách có hệ thống cơ chế kiểu dữ liệu do người dùng định nghĩa và cơ chế so khớp mẫu (`match`) trong ViScript phiên bản 0.12.0. Trọng tâm bao gồm: bản ghi (`type`), kiểu liệt kê có dữ liệu đi kèm (`enum`), bí danh kiểu, biểu thức `with`, phương thức trong `impl`, cơ chế vét cạn của `match`, các mẫu phạm vi, cũng như cách kết hợp `Option`/`Result` với các toán tử `?`, `??` và `else`. Tài liệu đồng thời mô tả các thuộc tính dẫn xuất (`derives`) được hỗ trợ và những giới hạn cần lưu ý khi sử dụng.

## Phạm vi

- Nội dung dựa trên hành vi ngôn ngữ lõi của ViScript 0.12.0 và các ví dụ sử dụng mô-đun `std/json` khi minh hoạ dẫn xuất `Json`.
- Tài liệu không giả định sự tồn tại của API ngoài các ví dụ đã nêu.
- Phần generic chỉ trình bày ở mức tối giản; các trường hợp nâng cao (ràng buộc, lồng/đảo tham số phức tạp, v.v.) được trình bày ở tài liệu chuyên biệt.
- Bảng dưới đây tóm tắt ánh xạ giữa nhu cầu biểu diễn và cấu trúc ngôn ngữ tương ứng.

| Nhu cầu biểu diễn | Cấu trúc khuyến nghị |
|---|---|
| Nhóm dữ liệu có tên trường | `type` + hàm dựng `Ten(...)` |
| Một trong nhiều trạng thái | `enum` + `match` |
| Giá trị có thể vắng mặt | `T?` + `??` / `match` / `else` |
| Thao tác có thể thất bại | `Result[T, E]` + `?` / `match` |
| Tuần tự hoá/giải tuần tự hoá JSON | `derives Json` + `to_json` / `from_json` |
| So sánh theo giá trị bằng phương thức | `derives Eq` + `.eq()` (toán tử `==` không yêu cầu `Eq`) |

## Kiểu dữ liệu (record/enum/alias)

### Bản ghi và bí danh kiểu

Bản ghi được khai báo bằng `type Ten:` theo sau là các trường dạng `trường: Kiểu`. Một trường có thể có giá trị mặc định bằng cú pháp `= expr`. Bí danh kiểu được khai báo bằng `type Id = int`.

Giá trị bản ghi được dựng bằng tên kiểu: `Ten(ten: "Áo", gia: 120)`. Trường đã có giá trị mặc định có thể được lược bỏ khi dựng. Cú pháp dựng rỗng `Ten()` chỉ hợp lệ khi **mọi** trường đều có giá trị mặc định; nếu còn trường bắt buộc, người dùng phải chỉ định trường đó theo tên. Literal ẩn danh dạng `{…}` **không** tự điền giá trị mặc định cho trường bị thiếu.

Biểu thức `a with truong: giá_trị` tạo một **bản sao** của `a` với trường được chỉ định thay đổi; giá trị gốc không bị biến đổi. Khi gọi phương thức trên kết quả của `with`, biểu thức kết quả cần có chú thích kiểu (ví dụ `let b: SanPham = a with …`).

`with` cũng hỗ trợ cập nhật theo đường dẫn chấm, ví dụ `a with b.c.d: 9`. Phép cập nhật này tạo bản sao tại các tầng liên quan, dùng chung các tiền tố không thay đổi, và giữ nguyên giá trị gốc. Nếu tên trường không tồn tại ở bất kỳ tầng nào, trình biên dịch báo lỗi `VS0405`; nếu đi qua một trường không phải bản ghi, trình biên dịch báo lỗi `VS0412`.

Phương thức được khai báo trong khối `impl Ten:` với chữ ký dạng `fn m(self, …)`. Cú pháp khai báo phương thức không dùng dạng `fn self.m`.

```python
type SanPham:
    ten: str
    gia: int
    so_luong: int = 1

impl SanPham:
    fn tong_tien(self) -> int:
        self.gia * self.so_luong

fn main():
    let a = SanPham(ten: "Áo", gia: 120, so_luong: 3)
    print(a.tong_tien())
    print(a)
    let b: SanPham = a with so_luong: 5
    print(b.tong_tien())
    print(a == b)
    print(SanPham(ten: "Mũ", gia: 50).so_luong)
```

### Kiểu liệt kê (enum)

Một `enum` định nghĩa tập biến thể (variant) hữu hạn. Variant có dữ liệu đi kèm (payload) được dựng theo vị trí, ví dụ `Dat(80)`. Variant rỗng có thể được dựng có tiền tố kiểu, ví dụ `TrangThai.Cho`; tại vị trí đã có kiểu đích, có thể viết dạng trần `Cho` (chẳng hạn `let s: TrangThai = Cho` hoặc khi truyền đối số `f(Cho)`). Khi không có kiểu đích, việc viết trần sẽ gây lỗi `VS0301` kèm gợi ý dùng dạng có tiền tố `TrangThai.Cho`. Trong mẫu của `match`, tên biến thể rỗng được viết ở dạng trần (ví dụ `Cho`).

```python
enum TrangThai:
    Cho
    Dat(diem: int)
    Rot(diem: int)

fn mo_ta(t: TrangThai) -> str:
    match t:
        Cho: "đang chờ"
        Dat(d) if d >= 50: "đạt {d}"
        Dat(d): "đạt thấp {d}"
        Rot(d): "rớt {d}"

fn main():
    print(mo_ta(TrangThai.Cho))
    print(mo_ta(Dat(80)))
    print(mo_ta(Dat(30)))
    print(mo_ta(Rot(10)))
```

### Bản ghi chứa enum

Bản ghi có thể chứa trường thuộc kiểu enum. Khi so khớp mẫu bản ghi, mẫu phải nêu đủ các trường cần quan tâm hoặc dùng `..` để bỏ qua phần còn lại. Việc lồng trực tiếp mẫu enum vào bên trong mẫu bản ghi ở đầu nhánh (ví dụ `{trang_thai: Xong(diem), ..}`) không được chấp nhận (`VS0201`); cách tiếp cận phù hợp là tách thành hai lần `match` hoặc khớp bản ghi rồi truy cập trường.

```python
enum TrangThai:
    Cho
    Xong(diem: int)

type Don:
    ma: str
    trang_thai: TrangThai

fn main():
    let d = Don(ma: "A1", trang_thai: Xong(80))
    print(d)
    match d:
        {ma, ..}:
            match d.trang_thai:
                Xong(diem): print(diem)
                Cho: print("chờ")
    print(Don(ma: "A2", trang_thai: TrangThai.Cho).ma)
```

### Generic ở mức tối giản

ViScript hỗ trợ khai báo kiểu generic và hàm generic ở mức cơ bản. Ví dụ, `type Hop[T]: gia_tri: T` định nghĩa một bản ghi tham số hoá; có thể dùng dưới dạng `Hop[int]`. Hàm generic được khai báo như `fn lay[T](h: Hop[T]) -> T`.

```python
type Hop[T]:
    gia_tri: T

fn lay[T](h: Hop[T]) -> T:
    h.gia_tri

fn main():
    let h = Hop[int](gia_tri: 8)
    print(lay(h))
    print(h.gia_tri)
```

Các trường hợp generic nâng cao (kể từ bản ghi/enum generic nhiều tham số, phương thức generic, lồng/đảo tham số, đệ quy kiểu generic, và các ràng buộc chưa được cưỡng chế) nằm ngoài phạm vi tài liệu này; xem thêm [Xử lý generic](xu-ly-generic.md).

## So khớp mẫu và vét cạn

Biểu thức `match` so khớp một giá trị với các nhánh mẫu theo thứ tự. Đối với `enum`, `match` phải phủ hết mọi biến thể; nếu thiếu, trình biên dịch báo lỗi `VS0402`. Điều kiện bảo vệ (`guard`) dạng `if` trên nhánh **không** được tính là bằng chứng phủ đủ nhánh. Mẫu hoặc (`or-pattern`) dạng `A(x) | B(x)` cho phép gộp nhiều biến thể vào cùng một nhánh khi các ràng buộc của mẫu được thoả mãn.

Khi so khớp bản ghi, mẫu cần nêu đủ các trường được quan tâm hoặc dùng `..` để bỏ qua phần còn lại. Như đã nêu ở phần trước, mẫu lồng trực tiếp trong đầu nhánh bản ghi (ví dụ `{trang_thai: Xong(diem), ..}`) không được chấp nhận (`VS0201`); cần tách thành các bước `match` riêng.

### Mẫu phạm vi

Mẫu phạm vi áp dụng cho các kiểu có thứ tự so sánh được: `int`, `char`, `str`, `float`, `percent`, `duration`, `size`. Ba dạng được hỗ trợ:

- `lo..hi`: nửa mở, không bao gồm `hi`.
- `lo..=hi`: đóng, bao gồm cả `hi`.
- `lo..`: mở phía trên, bao gồm `lo`.

Chỉ cho phép mở phía trên; dạng `..hi` không phải cú pháp mẫu hợp lệ (`VS0201`). Cần phân biệt mẫu phạm vi với biểu thức phạm vi `a..b` được dùng ở ngữ cảnh khác.

```python
fn main():
    match 10:
        0..10: print("nửa mở: 10 trong")
        _: print("nửa mở: 10 ngoài")
    match 10:
        0..=10: print("đóng: 10 trong")
        _: print("đóng: 10 ngoài")
    match 'm':
        'a'..='z': print("chữ thường")
        _: print("khác")
    match 20:
        18..: print("từ 18 trở lên")
        _: print("dưới 18")
```

Khi so khớp phạm vi trên `str` hoặc `char`, phép so sánh dựa trên **mã điểm Unicode** (codepoint), không dựa trên thứ tự đối chiếu theo ngôn ngữ (collation). Với `float`, giá trị `NaN` không khớp bất kỳ mẫu phạm vi nào; nếu cần xử lý, nên dùng nhánh bắt tất cả `_` hoặc một nhánh riêng phù hợp với logic chương trình.

## Option/Result và derives

### `Option`, `Result` và các toán tử hỗ trợ

ViScript cung cấp `Option` (`T?`) và `Result[T, E]` để biểu diễn sự vắng mặt của giá trị và lỗi có thể phục hồi.

- Toán tử `?` lan truyền `None` hoặc `Err` sớm ra khỏi hàm hiện tại; hàm gọi phải trả về kiểu tương thích (cùng loại `Option` hoặc `Result` tương ứng).
- Biểu thức `x ?? mặc_định` hạ một lớp `Option`, trả về giá trị bên trong hoặc giá trị mặc định.
- Cú pháp `xs[i]?` là phép chỉ mục có kiểm tra, trả về `Option` thay vì gây dừng chương trình khi chỉ số không hợp lệ.
- Cấu trúc `let v = f() else:` cho phép thoát sớm khi gặp trường hợp lỗi/vắng mặt; khối `else` phải thoát khỏi luồng điều khiển trên mọi nhánh (ví dụ bằng `return`, `break`, v.v.).
- `match` vẫn là cách biểu đạt rõ ràng nhất khi cần xử lý tường minh cả hai nhánh.

```python
fn nua(x: int) -> Result[int, str]:
    if x < 0:
        Err("âm")
    else:
        Ok(x)

fn tinh(x: int) -> Result[int, str]:
    let v = nua(x)?
    Ok(v + 1)

fn main():
    match tinh(5):
        Ok(n): print("ok {n}")
        Err(e): print("lỗi {e}")
    match tinh(-1):
        Ok(n): print("ok {n}")
        Err(e): print("lỗi {e}")
    let co: int? = None
    print(co ?? -1)
    let xs = [10, 20]
    print(xs[1]? ?? 0)
```

### Dẫn xuất `Eq`, `Show`, `Json`, `Default`, `Ord`, `Hash`

ViScript hỗ trợ sáu thuộc tính dẫn xuất: `Eq`, `Show`, `Json` và (trên `main`, `0.13.0` chưa phát hành, `ST-1388`) `Default`, `Ord`, `Hash`. Trait chuẩn `Default`/`Ord`/`Hash` cũng `impl` tay được và `impl` người dùng ưu tiên hơn derives.

- `Eq`: cho phép so sánh bằng phương thức `.eq()`. Kiểu có chứa `float` (kể cả lồng bên trong) không được dẫn xuất `Eq`. Toán tử `==` hoạt động sẵn mà không yêu cầu khai báo `Eq`.
- `Show`: cung cấp phương thức `.show()` để biểu diễn chuỗi.
- `Json`: cung cấp `.to_json()` và `Ten.from_json(j)`. Với enum, biến thể rỗng được mã hoá thành chuỗi (ví dụ `"Dung"`), còn biến thể có payload được mã hoá thành đối tượng dạng `{"Di":3}`.
- `Default`: `T.default()`/`T.default[int]()` dựng giá trị mặc định (số 0, `false`, chuỗi rỗng, container rỗng, `None`, record đủ trường; enum chọn biến thể đầu tiên dựng được). **Chưa có** `#[default]`; trường là instantiation generic lồng chưa dò sâu; trường/biến thể kiểu hàm, `cap`/`Chan`/`Task`/`ref`/`weak`/`stream`/`dyn Trait`, đệ quy vô hạn hoặc enum không dựng được ⇒ `VS0403` (`t0630`/`t0631`).
- `Ord`: sinh `cmp(self, other) -> int` trả `-1/0/1` theo thứ tự trường/variant khai báo; hỗ trợ lồng `list`/`set`/`map`/`Option`/`Result`/record/enum; từ chối `float`/hàm/`cap`/`Chan`/`Task`/`ref`/`weak`/`stream`/`dyn Trait` ⇒ `VS0403` (`t0628`). Cũng dùng được qua phương thức phổ quát `x.cmp(y)` và ràng buộc `[T: Ord]`.
- `Hash`: sinh `hash(self) -> int` FNV-1a 64-bit (63-bit không âm), set/map băm không phụ thuộc thứ tự chèn; từ chối `float`/hàm/kiểu không băm ổn định ⇒ `VS0403` (`t0629`); dùng qua `x.hash()` và ràng buộc `[T: Hash]`.

Các ràng buộc của `Json` cần được tuân thủ: không áp dụng cho trường có kiểu hàm hoặc `cap`; `derives Json` trên kiểu generic được hỗ trợ theo từng thể hiện hóa (ST-871), nhưng thể hiện hóa đệ quy hoặc chứa `cap`/`Task` bị từ chối. Ngoài ra, việc mã hoá `map[int, …]` bằng JSON là một trường hợp gây dừng chương trình (trap).

```python
use std/json

type CauHinh derives Json:
    host: str
    port: int

enum Buoc derives Json:
    Di(buoc: int)
    Dung

fn main():
    let c = CauHinh(host: "127.0.0.1", port: 8080)
    print(json.encode(c.to_json()))
    match CauHinh.from_json(c.to_json()):
        Ok(x): print("{x.host}:{x.port}")
        Err(e): print(e.message)
    print(json.encode(Buoc.Di(3).to_json()))
    match Buoc.from_json(Buoc.Di(3).to_json()):
        Ok(b):
            match b:
                Di(n): print("đi {n}")
                Dung: print("dừng")
        Err(e): print(e.message)
```

## Trường hợp biên/giới hạn

Phần này tổng hợp các tình huống dễ gây nhầm lẫn hoặc bị từ chối bởi trình biên dịch.

### Dựng giá trị và mẫu

- **Variant rỗng và ngữ cảnh kiểu đích**: có thể viết `TrangThai.Cho`. Tại vị trí đã có kiểu đích, cũng có thể viết dạng trần `Cho` (ví dụ `let s: TrangThai = Cho` hoặc khi truyền đối số). Khi không có kiểu đích, dạng trần gây lỗi `VS0301` kèm gợi ý dùng dạng có tiền tố. Trong mẫu của `match`, tên biến thể rỗng được viết ở dạng trần.
- **Payload của variant được dựng theo vị trí**: ví dụ `Dat(80)`. Dạng có tên trường như `Dat(diem: 80)` không hợp lệ (`VS0401`).
- **Literal ẩn danh `{…}` không tự điền mặc định**: trường có giá trị mặc định chỉ được lược bỏ khi dựng bằng tên kiểu. Literal ẩn danh thiếu trường sẽ bị báo lỗi `VS0412`.
- **Trường trùng tên** trong bản ghi gây lỗi `VS0412`.
- **Kiểu đệ quy** cần được biểu diễn qua `Option` (ví dụ `next: Node?`) hoặc thông qua enum có mang chính kiểu đó.

### `with` và chú thích kiểu

- **`with` lồng cần dấu ngoặc**: viết `(u with a: 1) with b: 2`. Nếu viết `u with a: 1 with b: 2`, từ khoá `with` phía sau sẽ bị hiểu là thuộc về giá trị `1`, dẫn tới lỗi `VS0412` (ví dụ thông báo dạng "with cần bản ghi, được str/int").
- **Kết quả của `with` cần chú thích kiểu khi gọi phương thức**: ví dụ `let b: Ten = a with …`; nếu thiếu, có thể gặp lỗi `VS0403`.
- **Đường dẫn chấm trong `with`**: cập nhật sâu như `a with b.c.d: 9` là hợp lệ; trường lạ ở bất kỳ tầng nào báo `VS0405`, còn đi qua trường không phải bản ghi báo `VS0412`.

### So khớp mẫu

- **`match` phải vét cạn** đối với enum: thiếu nhánh, chỉ có nhánh có `guard`, hoặc khớp `int` mà không có nhánh bắt tất cả `_` đều dẫn tới `VS0402`.
- **`let … else` không thay thế được `match`** khi mục tiêu là xử lý tường minh nhiều nhánh.
- **Mẫu lồng trong đầu nhánh bản ghi** (ví dụ `{trang_thai: Xong(diem), ..}`) không hợp lệ (`VS0201`); cần tách thành các bước `match` riêng.
- **Mẫu phạm vi**: chỉ hỗ trợ mở phía trên (`lo..`); dạng `..hi` không phải cú pháp mẫu hợp lệ (`VS0201`). So sánh `str`/`char` theo mã điểm Unicode, không theo collation ngôn ngữ. Giá trị `NaN` của `float` không khớp bất kỳ mẫu phạm vi nào.

### Dẫn xuất và generic

- **`Eq` cấm `float`**, kể cả khi `float` nằm lồng trong cấu trúc dữ liệu (như danh sách hoặc bản ghi).
- **Phương thức của dẫn xuất**: gọi `.to_json()` hoặc `.eq()` trên kiểu chưa khai báo dẫn xuất tương ứng sẽ gây lỗi `VS0403`.
- **`Json`** không hỗ trợ trường có kiểu hàm hoặc `cap`; với kiểu generic, `derives Json` sinh theo từng thể hiện hóa (ví dụ `Hop.from_json[int](../j)`, ST-871), còn thể hiện hóa đệ quy hoặc chứa `cap`/`Task` bị từ chối. Việc mã hoá `map[int, …]` bằng JSON gây trap.
- **Generic** đã hỗ trợ `derives Eq/Show/Json` theo thể hiện hóa; một số ràng buộc nâng cao (biến thiên độ dài `...xs: T`…) xem [`xu-ly-generic.md`](xu-ly-generic.md).

## Tham chiếu

- [Xử lý generic](xu-ly-generic.md)
- [Xử lý trait](xu-ly-trait.md)
- [Xử lý lỗi](xu-ly-loi.md)
- [Xử lý JSON](xu-ly-json.md)
