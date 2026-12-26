<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển đổi từ C/C++ sang ViScript

## Mục tiêu

Tài liệu này cung cấp một khung ánh xạ có hệ thống giữa các khái niệm lập trình phổ biến trong C/C++ và các cấu trúc tương ứng trong ViScript. Mục tiêu của tài liệu là hỗ trợ người đã quen với C/C++ nhận diện sự khác biệt về mô hình dữ liệu, cú pháp, cơ chế xử lý lỗi và cách tổ chức chương trình, từ đó chuyển đổi mã nguồn một cách có kiểm soát và giảm thiểu lỗi ngữ nghĩa.

## Phạm vi

- Tài liệu áp dụng cho ViScript **v0.55.0**.
- Nội dung tập trung vào các cấu trúc ngôn ngữ cốt lõi và một số mô-đun thư viện chuẩn thường gặp trong quá trình chuyển đổi: `std/str`, `std/bytes`.
- Tài liệu không nhằm thay thế đặc tả ngôn ngữ; các trường hợp cần mô tả đầy đủ về kiểu, khớp mẫu, generic, xử lý lỗi hoặc mô-đun nên tham chiếu các tài liệu chuyên đề tương ứng.
- Các ví dụ được trình bày theo cú pháp ViScript hiện hành và có thể kiểm tra bằng công cụ dòng lệnh `vis`.

## Ánh xạ khái niệm C/C++ -> ViScript

| Khái niệm C/C++ | Biểu đạt trong ViScript | Ghi chú |
|---|---|---|
| `#include`, `using` | `use std/bytes`, `use std/str`; `use ./lib`; `from ./lib use ten` | `use ./lib` gọi qua tiền tố mô-đun (`lib.fn()`); `from ./lib use ten` đưa tên vào phạm vi hiện tại. |
| `struct` / `class` + phương thức | `type Ten:` + `impl Ten:` | Phương thức nhận `self`. Không có kế thừa lớp; có thể dùng `trait` hoặc bao trường. |
| `enum` / `enum class` | `enum` với biến thể có hoặc không có tải dữ liệu | Biến thể rỗng dựng bằng `Mau.Do`; biến thể có tải dữ liệu dựng bằng `Xanh(7)`. |
| Con trỏ, tham chiếu cấp thấp, `new`/`delete`, `malloc`/`free` | Không hỗ trợ | ViScript quản lý giá trị theo mô hình giá trị; danh sách (`list`) và `bytes` được cấp phát và quản lý tự động. |
| `char*`, `std::string`, `char` | `str` (UTF-8) | Một ký tự Unicode scalar vẫn là `str` có độ dài 1 scalar; không có kiểu `char` riêng. |
| `int`, `double`, `bool` | `int` (i64), `float`, `bool` | `/` cho kết quả thực; `//` cho chia nguyên. |
| `++`, `--` | Không hỗ trợ | Dùng `x += 1` hoặc `x -= 1`. |
| `for (i=0; i<n; i++)`, `while` | `for i in 0..n`, `for i in 0..=n`, `for x in xs`, `while` | Thân khối viết sau dấu `:`; không có khối `{}` trần. |
| `switch` | `match` | `match` yêu cầu vét cạn các nhánh; thiếu nhánh gây lỗi `VS0402`. |
| Exception, mã lỗi đặc biệt, `nullptr` | `Result[T, E]`, `Option`/`T?`, `None` | `?` lan truyền `Err`; `?.` và `??` chỉ áp dụng cho `Option`. |
| Template | Generic `f[T]` | Có thể khai báo ràng buộc `[T: Trait]`; ràng buộc được kiểm tra ở giai đoạn kiểm kiểu. |
| Macro, `#define` | Không hỗ trợ | Dùng hằng (`const`) hoặc hàm. |
| `printf` | `print(...)`, nội suy chuỗi `"{x}"` | Nội suy chuỗi dùng trực tiếp biểu thức trong mẫu chuỗi. |

## Ví dụ đối chiếu

### 1. Biến, vòng lặp và số học

Trong C/C++, biến đổi số thường dùng `++/--` và vòng lặp `for` ba thành phần. Trong ViScript, cú pháp vòng lặp dựa trên miền giá trị (`range`) hoặc duyệt phần tử, và phép cập nhật dùng toán tử gán kết hợp.

```python
fn main():
    var tong = 0
    for i in 0..=4:
        tong += i
    var n = 3
    while n > 0:
        n -= 1
    print(tong, n, 7 / 2, 7 // 2)
    print("xin chào {tong}")
```

Nhận xét:
- `7 / 2` cho kết quả `3.5` (chia thực).
- `7 // 2` cho kết quả `3` (chia nguyên).
- Không sử dụng `++` hoặc `--`.

### 2. Kiểu dữ liệu tự định nghĩa và phương thức

Cấu trúc dữ liệu trong ViScript được khai báo bằng `type`, còn phương thức được định nghĩa trong khối `impl`. Ngôn ngữ không sử dụng con trỏ và không có cấp phát/hủy thủ công.

```python
type Diem:
    x: int
    y: int

impl Diem:
    fn tong(self) -> int:
        self.x + self.y

fn main():
    let d = Diem(x: 1, y: 2)
    var xs = [1, 2]
    var ys = xs
    ys.push(3)
    print(d.tong(), xs, ys)
```

Nhận xét:
- Không có `new` hay `delete`.
- Phép gán giá trị danh sách có ngữ nghĩa sao chép khi ghi (COW): thay đổi `ys` không làm thay đổi `xs`.
- Phương thức nhận `self` theo cú pháp của ViScript, không dùng `this` hay `&self`.

### 3. Enum và khớp mẫu

`match` trong ViScript đóng vai trò thay thế `switch`, nhưng có yêu cầu vét cạn để đảm bảo mọi biến thể được xử lý.

```python
enum Mau:
    Do
    Xanh(int)
    Vang

fn ten(m: Mau) -> str:
    match m:
        Do: "đỏ"
        Xanh(n): "xanh {n}"
        Vang: "vàng"

fn main():
    print(ten(Mau.Do), ten(Xanh(7)), ten(Mau.Vang))
```

Nhận xét:
- Biến thể không tải dữ liệu được viết trực tiếp trong mẫu (`Do`, `Vang`).
- Biến thể có tải dữ liệu được giải cấu trúc (`Xanh(n)`).

### 4. Xử lý lỗi và giá trị vắng mặt

ViScript không dùng exception theo mô hình C++ và không có `nullptr`. Lỗi có thể dự đoán được biểu diễn bằng `Result[T, E]`; giá trị có thể vắng mặt biểu diễn bằng `Option` (`T?`/`None`).

```python
fn chia(a: int, b: int) -> Result[int, str]:
    if b == 0:
        Err("chia 0")
    else:
        Ok(a // b)

fn main():
    print(chia(7, 2), chia(7, 0))
    let p: int? = None
    print(p ?? -1)
```

Nhận xét:
- `?` có thể dùng để lan truyền `Err` trong hàm trả về `Result`.
- `??` cung cấp giá trị mặc định khi gặp `None`.

### 5. Chuỗi, bytes và danh sách

ViScript phân biệt rõ `str` (chuỗi UTF-8), `bytes` (dãy byte), và `list` (danh sách). Không có `sizeof`; độ dài được truy vấn bằng hàm hoặc phương thức phù hợp với kiểu.

```python
use std/bytes
use std/str

fn main():
    let s = "đx"
    let ba = b"AB"
    var xs = [1, 2]
    xs.push(3)
    print(s.len(), str.byte_len(s), str.chars(s))
    print(bytes.len(ba), ba)
    print(xs.len(), xs)
```

Nhận xét:
- `s.len()` đếm số scalar Unicode của chuỗi.
- `str.byte_len(s)` trả về số byte UTF-8.
- `bytes.len(ba)` trả về số byte (cũng có thể gọi dạng phương thức `ba.len()`).

## Sai khác quan trọng

1. **Không có con trỏ và cấp phát thủ công**: ViScript không cung cấp con trỏ, tham chiếu cấp thấp, `new`/`delete`, `malloc`/`free`. Mô hình dữ liệu dựa trên giá trị và cơ chế COW cho các cấu trúc như danh sách.
2. **Không có tăng/giảm hậu tố hoặc tiền tố**: `++` và `--` không thuộc cú pháp ViScript; cần dùng `+= 1` hoặc `-= 1`.
3. **Ngữ nghĩa chia số khác C**: toán tử `/` thực hiện chia thực; chia nguyên dùng `//`. Tràn số nguyên `int` (i64) gây trap `VS0507` tại thời điểm chạy.
4. **Khớp mẫu phải vét cạn**: `match` yêu cầu xử lý đầy đủ các khả năng. Trường hợp thiếu nhánh bị từ chối với mã lỗi `VS0402`.
5. **Lỗi có thể dự đoán và lỗi bất biến**: `Result`/`Option` dùng cho luồng lỗi hoặc giá trị vắng mặt có chủ đích. Vi phạm bất biến của chương trình được biểu diễn bằng `panic`/trap, không xử lý như nhánh dữ liệu thông thường.
6. **Chuỗi là UTF-8, không phải mảng `char`**: không có kiểu `char` riêng; một ký tự Unicode scalar được biểu diễn như `str` có độ dài 1 scalar. Độ dài theo scalar và theo byte là hai phép đo khác nhau.
7. **Generic và ràng buộc trait**: cú pháp generic `f[T]` được hỗ trợ; ràng buộc `[T: Trait]` được kiểm tra ở giai đoạn kiểm kiểu. Tuy nhiên, mô hình generic/trait của ViScript vẫn khác C++ template (đặc biệt về khả năng chuyên biệt hoá và siêu lập trình).
8. **Không có macro tiền xử lý**: không có `#define` hay hệ macro văn bản. Cần thay bằng hằng, hàm, hoặc cấu trúc dữ liệu phù hợp.
9. **Một số khác biệt về kiểu và chuyển đổi**: `int` và `float` có thể phối hợp trong `+ - *` và so sánh; `//` và `%` chỉ áp dụng cho `int`. `int(float)` cắt phần thập phân về phía 0; giá trị `float` như `2.0` có thể được in là `2`; `NaN` không bằng chính nó.

## Lộ trình chuyển đổi

1. **Phân loại mã C/C++ theo mô hình bộ nhớ**: xác định các đoạn dùng con trỏ, cấp phát thủ công, hoặc chia sẻ đột biến. Ánh xạ các cấu trúc này sang giá trị, `list`, `bytes`, hoặc kiểu tự định nghĩa.
2. **Chuẩn hóa mô hình lỗi**: thay mã lỗi, exception và `nullptr` bằng `Result[T, E]` hoặc `Option` (`T?`/`None`). Quyết định rõ đâu là lỗi có thể phục hồi, đâu là vi phạm bất biến.
3. **Chuyển cấu trúc dữ liệu**: ánh xạ `struct`/`class` sang `type` + `impl`; thay cây kế thừa bằng tổ hợp dữ liệu hoặc `trait` khi phù hợp.
4. **Chuyển điều khiển luồng**: thay `switch` bằng `match` có vét cạn; thay vòng `for` kiểu C bằng `range` hoặc duyệt phần tử; loại bỏ `++`/`--`.
5. **Rà soát chuỗi và dữ liệu nhị phân**: phân biệt `str` UTF-8 và `bytes`. Kiểm tra lại các giả định về "ký tự", độ dài, và chỉ số.
6. **Kiểm tra bằng công cụ ViScript**: dùng `vis check` để kiểm tra tĩnh, `vis run` để chạy chương trình, và `vis test` khi có bộ kiểm thử. Với các phép toán số, bổ sung kiểm tra biên để tránh trap tràn số tại thời điểm chạy.
7. **Củng cố bằng tài liệu chuyên đề**: sau khi chuyển đổi lớp cú pháp cơ bản, đối chiếu các chủ đề chuyên sâu như generic, mẫu khớp, mô-đun và xử lý lỗi để đảm bảo ngữ nghĩa đúng.

## Tham chiếu

- [Kiểu dữ liệu và match](xu-ly-kieu-va-match.md)
- [Generic](xu-ly-generic.md)
- [Xử lý lỗi](xu-ly-loi.md)
- [Bytes và mã hóa](xu-ly-bytes-va-ma-hoa.md)
- [Danh sách](xu-ly-danh-sach.md)
- [Bắt đầu nhanh](guide/getting-started.md)
- [CLI](cli.md)
- [Đặc tả từ vựng ViScript](../SPEC-lex.md)
