<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Sổ tay cú pháp ViScript (tài liệu tra cứu nhanh)

## Mục tiêu

Tài liệu này cung cấp một bản tra cứu nhanh cho các cấu trúc cú pháp và quy ước thường dùng trong ViScript. Nội dung được tổ chức theo tác vụ để người đọc có thể tra cứu cú pháp, đối chiếu ví dụ và nhận biết các lỗi thường gặp trong thời gian ngắn, đồng thời vẫn giữ tính chính xác đối với ngữ nghĩa cơ bản của ngôn ngữ.

## Phạm vi

- Tài liệu áp dụng cho ViScript v0.50.0.
- Nội dung bao quát các chủ điểm nhập môn: biến và kiểu, hàm và lambda, vòng lặp, record/enum, so khớp mẫu (`match`), xử lý lỗi với `Result`/`Option`, mô-đun, quyền truy cập (`cap`) và kiểm thử (`test`).
- Các ví dụ được thiết kế để chạy trực tiếp với công cụ dòng lệnh `vis`; bảng đối chiếu chi tiết hơn giữa Python, Rust và TypeScript/JavaScript nằm ở tài liệu tham chiếu cuối trang.
- Tài liệu này không nhằm thay thế đặc tả ngôn ngữ hay hướng dẫn nhập môn đầy đủ; nó ưu tiên khả năng tra cứu nhanh.

## Cú pháp và quy ước cốt lõi

### Ràng buộc và khai báo

- `let` khai báo ràng buộc bất biến; `var` cho phép gán lại; `const` chỉ dùng ở cấp tệp và bắt buộc khai báo kiểu.
- Kiểu của tham số hàm là bắt buộc. Kiểu trả về ghi sau `->` khi cần làm rõ.
- Tham số mặc định/named dùng cú pháp `--ten: Kieu = gia_tri`; tham số biến thiên dùng `...rest: Kieu`.
- Hàm generic khai báo bằng `fn ten[T](x: T) -> T`; có thể gọi tường minh như `ten[int](../...)` hoặc để trình biên dịch suy luận.

### Literal, toán tử và cấu trúc điều khiển

- Literal có đơn vị được hỗ trợ: `5mb`, `250ms`, `50pct`. Literal byte và ký tự: `b"\x41"`, `'ố'`.
- Phủ định logic dùng `not` (không dùng `!`).
- Khoảng `0..n` là nửa mở; `0..=n` là khoảng đóng ở biên trên.
- Cấu trúc điều khiển gồm `if`/`elif`/`else` (không cần ngoặc), `for`, `while`, `loop:` với `break`/`continue`.

### Hàm, lambda và biểu thức

- Lambda có dạng `x => biểu_thức` hoặc `(x: int) => biểu_thức`.
- Biểu thức cuối của hàm có thể là giá trị trả về theo phong cách thân khối lệnh của ViScript.
- Các phương thức chuỗi/collection theo API chuẩn thư viện được gọi theo ngữ cảnh kiểu tương ứng (ví dụ `[1, 2].map(...)`).

### Kiểu dữ liệu, mẫu và xử lý lỗi

- `type` khai báo record; `impl` gắn phương thức cho kiểu. Phương thức nhận `self`; ngôn ngữ không dùng kế thừa lớp.
- `enum` được so khớp bằng `match` và yêu cầu vét cạn các nhánh. Variant rỗng có thể dựng bằng `TenEnum.Variant`; khi kiểu đích đã rõ (chú thích, tham số, hoặc ngữ cảnh `match`) cũng có thể dùng tên trần như `Cho`. Trong nhánh mẫu của `match`, tên variant rỗng viết ở dạng trần.
- `Option` (`T?`) dùng toán tử `??` để cung cấp giá trị mặc định, hoặc dùng `match`.
- `Result[T, E]` dùng `?` để lan truyền lỗi, hoặc xử lý tường minh bằng `match`/`else`. Không dùng `??` cho `Result`.

### Mô-đun, quyền và kiểm thử

- Nhập mô-đun chuẩn: `use std/str` (gọi `str.parse_int(...)`). Nhập mô-đun cục bộ: `use ./module` (gọi `module.fn()`).
- Nhập tên trực tiếp: `from ./module use cong` để gọi `cong()` trực tiếp (không dùng từ khóa làm tên nhập).
- Chỉ các ký hiệu có `pub` mới được xuất khẩu khỏi mô-đun khi cần dùng từ bên ngoài.
- Quyền tài nguyên khai báo ở chữ ký `main`, ví dụ `cap[Dir] @ p"." (write)`, và được truyền xuống hàm phụ dưới dạng biến.
- Hàm kiểm thử dùng `test fn`, đặt trong tệp riêng (không có `fn main`) và chạy bằng lệnh `vis test`.

## Bảng tra nhanh theo tác vụ

| Tác vụ | Cú pháp gợi ý | Ghi chú |
|---|---|---|
| Khai báo biến | `let a = 1` · `var b = 2` · `const N: int = 10` | `const` chỉ ở cấp tệp và phải có kiểu. |
| Định nghĩa hàm | `fn f(a: int, --b: int = 2, ...rest: int) -> int:` | Tham số bắt buộc có kiểu; có hỗ trợ mặc định/named và variadic. |
| Hàm generic | `fn id[T](x: T) -> T:` | Gọi `id[int](../41)` hoặc để suy luận kiểu. |
| Lambda | `x => x * 2` · `(x: int) => x * 2` | Dùng cho callback hoặc biểu thức ngắn. |
| Vòng lặp | `for i in 0..3:` · `0..=n` · `while ...:` · `loop:` | `0..n` nửa mở; dùng `break`/`continue` khi cần. |
| Rẽ nhánh | `if ...:` / `elif ...:` / `else:` | Không cần ngoặc quanh điều kiện. |
| Giá trị vắng mặt | `let x: int? = None` · `x ?? -1` | `??` chỉ áp dụng cho `Option`. |
| Lỗi có thể phục hồi | `Result[T, E]` · `?` · `match` / `else` | `?` lan truyền lỗi; `match` xử lý tường minh. |
| Record và phương thức | `type Ten:` · `impl Ten:` · `fn m(self) -> ...` | Không có kế thừa; phương thức gắn qua `impl`. |
| Enum và so khớp | `match t:` với các nhánh variant | `match` phải vét cạn; variant rỗng có thể viết `TrangThai.Cho` hoặc tên trần khi kiểu đích đã rõ. |
| Mô-đun | `use std/str` · `use ./lib` · `from ./lib use cong` | `use ./lib` gọi qua `lib.cong()`; `from ... use` gọi tên trực tiếp. |
| Quyền tài nguyên | `fn main(goc: cap[Dir] @ p"." (write)):` | Khai báo `cap` ở chữ ký `main`, không khai trong thân hàm. |
| Kiểm thử | `test fn ten():` | Đặt tệp riêng, không cùng `fn main`; chạy bằng `vis test`. |
| Chú thích/tài liệu | `# ...` · `## ...` | `##` dùng cho tài liệu sinh bởi `vis doc`; `pub` để xuất khẩu ký hiệu. |

## Ví dụ ngắn

### Ví dụ 1. Biến, literal và điều khiển cơ bản

```python
const N: int = 10

fn main():
    let a = 1
    var b: int = 2
    b += 3
    let c: char = 'ố'
    print(a, b, N, 3.5, true, c, b"\x41")
    print(5mb, 250ms, 50pct, 7 / 2, 7 // 2, not false)
    print([1, 2], {"a": 1}, set{1, 2})
    if a > 0:
        print("dương")
    elif a == 0:
        print("không")
    else:
        print("âm")
    for i in 0..3:
        print(i)
```

### Ví dụ 2. Hàm, generic, lambda và vòng lặp

```python
fn cong(a: int, --b: int = 10) -> int:
    a + b

fn tong(a: int, ...rest: int) -> int:
    var s = a
    for x in rest:
        s = s + x
    s

fn id[T](x: T) -> T:
    x

fn main():
    print(cong(1), cong(1, --b: 5), tong(1, 2, 3))
    let nhan_doi = (x: int) => x * 2
    print(id[int](41), nhan_doi(3), [1, 2].map(nhan_doi))
    var i = 0
    while i < 3:
        i += 1
        if i == 2:
            continue
        print("w{i}")
    loop:
        break
    print("xong")
```

### Ví dụ 3. Record, enum, `match` và `Result`

```python
enum TrangThai:
    Cho
    Dat(diem: int)

type SanPham:
    ten: str
    gia: int
    so_luong: int = 1

impl SanPham:
    fn tong_tien(self) -> int:
        self.gia * self.so_luong

fn mo_ta(t: TrangThai) -> str:
    match t:
        Cho: "chờ"
        Dat(d): "đạt {d}"

fn nua(x: int) -> Result[int, str]:
    if x < 0:
        Err("âm")
    else:
        Ok(x)

fn tinh(x: int) -> Result[int, str]:
    let v = nua(x)?
    Ok(v + 1)

fn main():
    let a = SanPham(ten: "Áo", gia: 120, so_luong: 3)
    print(a.tong_tien(), mo_ta(Dat(80)))
    match tinh(5):
        Ok(n): print("ok {n}")
        Err(e): print("lỗi {e}")
    let co: int? = None
    print(co ?? -1)
```

### Ví dụ 4. Mô-đun, quyền truy cập và kiểm thử

```python
use std/str

fn main(goc: cap[Dir] @ p"." (write)):
    print(str.parse_int("42") ?? 0)
    print("có cap")
```

```python
test fn cong_dung():
    assert 1 + 1 == 2
```

## Giới hạn/lưu ý

Các điểm sau là những lỗi hoặc hiểu nhầm thường gặp khi viết ViScript:

| Tình huống | Hệ quả | Cách viết đúng |
|---|---|---|
| Khai báo tham số hàm không có kiểu, ví dụ `fn f(a)` | Lỗi `VS0201`. | Ghi rõ kiểu: `fn f(a: int)`. |
| Dùng `const` trong thân hàm | Lỗi `VS0201` hoặc `VS0204` tùy ngữ cảnh. | Dùng `let`/`var` trong thân hàm; `const` chỉ ở cấp tệp. |
| Gán lại cho biến khai báo bằng `let` | Lỗi `VS0413`. | Dùng `var` nếu cần gán lại. |
| `match` thiếu nhánh | Lỗi `VS0402`; nhánh có guard không được tính là phủ đầy đủ. | Bổ sung đủ nhánh hoặc nhánh mặc định phù hợp. |
| Dùng `x++` hoặc `!true` | Lỗi `VS0201`. | Dùng `x += 1` và `not true`. |
| Dùng `??` trên `Result` | Lỗi `VS0412`. | `??` chỉ cho `Option`; với `Result` dùng `match` hoặc `else`. |
| Dựng variant rỗng bằng tên trần khi không có kiểu đích | `VS0301` (không suy ra được biến thể). | Dùng `TrangThai.Cho`, hoặc thêm kiểu đích rõ rồi dùng tên trần `Cho`. Trong pattern `match` viết `Cho`. |
| Khai báo `cap` trong thân hàm | Lỗi `VS0201`. | Khai báo `cap` ở chữ ký `main` và truyền biến xuống. |
| Đặt `main` và `test fn` trong cùng một tệp | `vis test` báo `VS0302`. | Tách kiểm thử sang tệp riêng. |
| Đặt tên biến là `ok` | Có thể đụng constructor `Ok` (`VS0203`). | Đổi sang tên biến khác. |
| Nội suy ký tự dạng `'{c}'` | Lỗi `VS0105`. | Dùng chuỗi nội suy: `"{c}"`. |

## Tham chiếu

- [Bắt đầu nhanh](guide/getting-started.md) — hướng dẫn cài đặt và chạy chương trình đầu tiên.
- [Giao diện dòng lệnh (CLI)](cli.md) — tham chiếu lệnh `vis`, bao gồm `vis test` và `vis doc`.
- [Cheat sheet ViScript (Python / Rust / TS/JS)](../../CHEAT-SHEET-ViScript.md) — bảng đối chiếu cú pháp đa ngôn ngữ chi tiết hơn.
