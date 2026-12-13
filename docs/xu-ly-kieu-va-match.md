<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý kiểu và match thực hành

ViScript có **bản ghi** (`type`), **enum có payload**, `Option`/`Result` và `match` vét cạn.
Trang này đi từ khai báo, dựng giá trị, `with`, phương thức, tới `derives Json`/`Eq`/`Show`,
generic tối giản và các bẫy dựng/pattern hay gặp.

## 1. Bản ghi: khai, dựng, mặc định, `with`

- `type Ten:` + `trường: Kiểu`, giá trị mặc định `= expr`; alias kiểu viết `type Id = int`.
- Dựng bằng tên: `Ten(ten: "Áo", gia: 120)`; trường có mặc định được bỏ qua.
- **`Ten()`** rỗng được khi **mọi** trường có mặc định (`ST-823`); còn trường bắt buộc thì vẫn
  phải nêu tên. Literal ẩn danh `{…}` **không** tự điền mặc định (giữ quyết định VD-263).
- `a with truong: giá_trị` tạo **bản sao** đổi trường, gốc nguyên; kết quả `with` cần chú thích
  kiểu khi gọi method (`let b: SanPham = a with …`).
- **`with` lồng cần ngoặc**: `(u with a: 1) with b: 2`; viết `u with a: 1 with b: 2` thì `with`
  sau bị nuốt vào giá trị `1` (`VS0412: with cần bản ghi, được str/int`).
- **`with` theo đường dẫn chấm** (`ST-818`): `a with b.c.d: 9` tạo bản sao đổi trường sâu,
  gộp tiền tố dùng chung, gốc nguyên; trường lạ ở bất kỳ tầng nào ⇒ `VS0405`, đi qua trường
  không phải bản ghi ⇒ `VS0412`.
- Phương thức khai trong `impl Ten:` với `fn m(self, …)` — **không** phải `fn self.m`.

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

## 2. Enum và `match` vét cạn

Variant có payload dựng **vị trí** `Dat(80)`; variant rỗng dựng bằng `TrangThai.Cho`, hoặc
**trần** `Cho` khi vị trí đã có kiểu đích (`let s: TrangThai = Cho`, `f(Cho)`) — `ST-823`.
Không có kiểu đích thì `VS0301` gợi ý `TrangThai.Cho`; trong pattern vẫn viết trần `Cho`. `match` phải phủ hết variant, nếu không là
`VS0402`; guard `if` **không** tính là phủ nhánh. Or-pattern `A(x) | B(x)` gộp nhánh.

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

## 3. `Option`/`Result`: `?`, `??`, `else`

- `?` lan `None`/`Err` sớm; hàm gọi phải trả **cùng loại**.
- `x ?? mặc_định` hạ một lớp `Option`; `xs[i]?` là chỉ số có kiểm tra (không trap).
- `let v = f() else:` thoát sớm khi lỗi; khối `else` phải thoát mọi nhánh (`return`/`break`…).
- `match` vẫn là cách rõ nhất khi cần xử lý cả hai nhánh.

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

## 4. Bản ghi chứa enum

Pattern bản ghi cần đủ trường hoặc `..`; pattern lồng trực tiếp kiểu
`{trang_thai: Xong(diem), ..}` **không** hợp lệ (`VS0201`) — hãy `match` riêng trường hoặc dùng
`{ma, ..}` rồi truy cập `d.trang_thai`.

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

## 5. `derives`: `Json`, `Eq`, `Show`

Chỉ có ba derive: `Eq` (cấm `float`, kể cả lồng), `Show` (in `.show()`), `Json`
(`.to_json()`/`Ten.from_json(j)`). `==` chạy sẵn không cần `Eq`, nhưng `.eq()` thì cần. Enum
derive Json: variant rỗng thành chuỗi (`"Dung"`), variant payload thành `{"Di":3}`. `Json` cấm
trường hàm/`cap` và kiểu generic; khoá `map[int,…]` khi encode là trap.

```python
use std.json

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

Generic nâng cao (record/enum generic, method, lồng/đảo tham số, bound chưa enforce): [`xu-ly-generic.md`](xu-ly-generic.md).

## 6. Generic tối giản

Khai `type Hop[T]: gia_tri: T`, dùng `Hop[int]`; hàm generic `fn lay[T](h: Hop[T]) -> T`.
Generic chưa hỗ trợ `derives Json` và một số ràng buộc nâng cao — giữ ví dụ nhỏ.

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

## 7. Bảng chọn nhanh & bẫy

| Nhu cầu | Dùng |
|---|---|
| Nhóm dữ liệu có tên | `type` + `Ten(...)` |
| Một trong nhiều trạng thái | `enum` + `match` |
| Có thể vắng | `T?` + `??`/`match`/`else` |
| Có thể lỗi | `Result[T, E]` + `?`/`match` |
| In/lưu JSON | `derives Json` + `to_json`/`from_json` |
| So sánh chuẩn | `derives Eq` + `.eq()` (không cần cho `==`) |

Bẫy thường gặp:

- **Dựng variant rỗng phải có tiền tố**: `TrangThai.Cho`, không viết `Cho` (pattern thì ngược lại).
- **Payload dựng vị trí** (`Dat(80)`), không `Dat(diem: 80)` — dạng có tên là `VS0401`.
- **Literal `{…}` thiếu trường mặc định là `VS0412`**; chỉ dựng bằng tên mới bỏ được trường.
- **`match` thiếu nhánh/guard-only/`int` không `_` ⇒ `VS0402`**; `let … else` không thay được.
- **Pattern lồng trong đầu nhánh** (`{trang_thai: Xong(diem), ..}`) là `VS0201` — tách match.
- **`with` gọi method cần chú thích kiểu** (`let b: Ten = …`), thiếu là `VS0403`.
- **`Eq` cấm `float`** (kể cả trong list/record); `.to_json()`/`.eq()` không derive là `VS0403`.
- **Trường trùng tên** ⇒ `VS0412`; đệ quy dùng `next: Node?` hoặc enum mang chính nó.

## 8. Pattern range: `a..b`, `a..=b`, `a..`

Range pattern khớp kiểu **sắp được**: `int`, `char`, `str`, `float`, `percent`, `duration`,
`size`. Viết `lo..hi` là **nửa mở** (không gồm `hi`), `lo..=hi` gồm cả `hi`, còn `lo..` là
**mở phía trên** (gồm `lo`). Chỉ mở được phía trên — `..hi` không phải cú pháp pattern
(`VS0201`); `a..b` vẫn là range biểu thức bình thường ở chỗ khác.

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

Bẫy: pattern `str`/`char` so theo **codepoint**, không theo collation ngôn ngữ; `float` có
`NaN` không khớp range nào (dùng `_` hoặc nhánh `NaN` riêng nếu cần); pattern lồng trong đầu
nhánh vẫn là `VS0201` — tách `match` như §4.
