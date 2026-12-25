<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn chuyển đổi từ Python sang ViScript

## Mục tiêu

Tài liệu này cung cấp một hướng dẫn có tính hệ thống cho người đã quen Python khi tiếp cận ViScript v0.24.0. Trọng tâm của tài liệu là ánh xạ khái niệm, cú pháp và thói quen lập trình thường gặp sang các cấu trúc tương đương trong ViScript, đồng thời làm rõ những khác biệt ngữ nghĩa có thể gây lỗi khi chuyển đổi.

## Phạm vi

Tài liệu bao gồm các chủ đề cốt lõi: biến và kiểu dữ liệu, hàm, cấu trúc dữ liệu (`list`, `map`, `set`), chuỗi, điều khiển luồng, xử lý lỗi, và một số mẫu lập trình hàm thường dùng thay cho comprehension trong Python.

Tài liệu không nhằm thay thế tài liệu tham chiếu chi tiết của từng mô-đun hay từng tính năng ngôn ngữ. Các chủ đề chuyên sâu nên được tra cứu tại các trang liên quan trong mục Tham chiếu.

Các mô tả và ví dụ trong tài liệu này phù hợp với ViScript v0.24.0.

## Ánh xạ khái niệm Python -> ViScript

| Python | ViScript | Ghi chú |
|---|---|---|
| `print(f"{x}")` | `print("{x}")` | Nội suy chuỗi dùng `{biến}`; `print` nhận nhiều đối số cách nhau bởi khoảng trắng. |
| `None` / `True` / `False` | `None` / `true` / `false` | Viết hoa `True`/`False` sẽ gây lỗi chẩn đoán. |
| `len(x)` | `len(x)` hoặc `x.len()` | Hai cách gọi đều dùng được tùy ngữ cảnh. |
| `def f(a, b):` | `fn f(a: int, b: int) -> int:` | ViScript yêu cầu khai báo kiểu tham số; kiểu trả về có thể lược bỏ nếu trả về `()`. |
| `lambda x: x * 2` | `x => x * 2` | Có thể chú thích kiểu: `(x: int) => x * 2`. |
| `class A:` / kế thừa | `type A:` + `impl A:` | Không có kế thừa lớp; đa hình biểu diễn bằng `dyn Trait` khi phù hợp. |
| `try` / `except` | `Result[T, E]` + `?` / `match` | `panic` là bẫy dừng thực thi, không phải cơ chế bắt ngoại lệ. |
| `import math` | `use std/math` | Nạp mô-đun thư viện chuẩn bằng `use`. |
| `[x*x for x in xs]` | `xs.map(x => x * x)` | Dùng pipeline phương thức trên danh sách. |
| `[y for x in xs for y in f(x)]` | `xs.flat_map(x => f(x))` | Ánh xạ rồi làm phẳng một cấp. |
| `[f(x) for x in xs if f(x) is not None]` (mẫu lọc-ánh xạ) | `xs.filter_map(x => f(x))` | Kết hợp lọc và ánh xạ theo `Option`/kết quả phù hợp. |
| `range(n)` | `0..n` | Nửa mở, không gồm `n`; dùng `0..=n` nếu cần gồm biên trên. |
| `d.get(k, 0)` | `m.get_or(k, 0)` | `m.get(k)` trả `Option`, không nhận giá trị mặc định. |
| `sorted(xs)` | `list.sort(xs)` hoặc `xs.sort()` | `list.sort` trả danh sách mới. |
| `xs.append(v)` | `xs.push(v)` | Với ràng buộc `let`, cần gán lại kết quả theo quy tắc biến bất biến. |
| `"-".join(xs)` | `xs.join("-")` | `join` là phương thức của danh sách, không phải hàm `list.join`. |
| `x in xs` / `x not in xs` | `x in xs` / `x not in xs` | Cú pháp thành viên dùng được cho `list`, `set`, `map`, `str`, `range`. |
| `x is None` | `== None` hoặc `match` / `??` | So sánh/khớp mẫu với `Option` theo ngữ cảnh. |
| `7 / 2`, `7 // 2` | `7.0 / 2.0`, `7 // 2` | `/` luôn cho kết quả số thực; `//` là chia nguyên (chỉ cho `int`). |
| `with open(...) as f:` | `use std/fs` + `fs.read(...)` | Thao tác tệp cần quyền năng lực phù hợp (ví dụ `cap[Dir]`). |

## Ví dụ đối chiếu

### 1. Biến, kiểu và in

Python cho phép gán lại biến mặc định và có quy ước `True/False/None`. ViScript phân biệt `let` (bất biến) và `var` (có thể gán lại), đồng thời yêu cầu kiểu tường minh trong các tình huống không suy luận được (ví dụ giá trị khởi tạo là `None`).

```vis
fn main():
    let ten = "An"
    var tuoi = 20
    tuoi += 1
    let co: int? = None
    print("Xin chào, {ten}! tuoi={tuoi}")
    print(co, true, false)
```

Nhận xét:
- Nội suy chuỗi dùng cú pháp `{ten}`.
- `print` không hỗ trợ tham số `sep=` hoặc `end=` như Python.
- Kiểu `Option` được viết dưới dạng `T?`.

### 2. Danh sách, ánh xạ và tập hợp

ViScript dùng phương thức và hàm thư viện chuẩn cho thao tác dữ liệu. Một số hành vi khác với Python ở chỗ trả về giá trị mới hay cập nhật tại chỗ.

```vis
use std/list

fn main():
    print(list.sort([3, 1, 2]))
    let m = {"a": 1}
    print(m.get_or("z", 99), m.get("z"))
    print(set{3, 1, 3, 2})
    var ys = [1]
    ys.push(2)
    print(ys)
```

Nhận xét:
- `list.sort(xs)` trả danh sách mới; không nên giả định giống `list.sort()` tại chỗ của Python.
- `map` giữ thứ tự chèn.
- `m.get(k)` trả `Option`; `m.get_or(k, mac_dinh)` trả giá trị đã được mở gói theo mặc định.
- Khởi tạo tập hợp có thể dùng `set{...}` hoặc chuyển từ danh sách bằng `to_set()`; việc khử trùng giữ thứ tự xuất hiện.

### 3. Chuỗi

Tên hàm trong ViScript thiên về phong cách tường minh và nhất quán.

```vis
use std/str

fn main():
    print(str.trim("  ViScript  "))
    print("Vis".upper(), "VIS".lower())
    print("a,b,c".split(","))
    print(["a", "b"].join("-"))
    print("baNaNa".replace("Na", "X"))
    print("ViScript".find("Sc"))
```

Nhận xét:
- `strip` tương ứng với `trim`.
- `startswith`/`endswith` tương ứng với `starts_with`/`ends_with`.
- `join` là phương thức của danh sách: `xs.join("-")`.
- `replace` không nhận tham số đếm số lần thay thế; khi cần giới hạn số lần, dùng `str.replace_n`.
- `split` không nhận tham số giới hạn số phần tách kiểu `maxsplit`; khi cần, dùng `str.splitn`.

### 4. Điều kiện và vòng lặp

ViScript không dùng quy ước "truthiness" của Python. Điều kiện phải là biểu thức logic rõ ràng.

```vis
use std/list

fn main():
    for i in 0..3:
        print(i)
    for (i, x) in ["a", "b"].enumerate():
        print("{i}:{x}")
    print(list.zip([1, 2, 3], [10, 20]))
    var n = 0
    while n < 2:
        n += 1
    print("n={n}")
```

Nhận xét:
- `0..3` duyệt `0, 1, 2`; biên phải `3` chỉ được bao gồm khi dùng `0..=3`.
- `enumerate()` là phương thức của danh sách.
- `zip` trả danh sách lồng; không nên viết `for (a, b) in zip(...)`. Cách an toàn là duyệt từng phần tử rồi truy cập `p[0]`, `p[1]`.

### 5. Hàm, hàm ẩn danh và kiểu dữ liệu có cấu trúc

ViScript không dùng mô hình lớp/kế thừa của Python. Thay vào đó, chương trình tổ chức dữ liệu bằng `type` và hành vi bằng `impl`.

```vis
type Diem:
    x: int
    y: int

impl Diem:
    fn tong(self) -> int:
        self.x + self.y

fn cong(a: int, b: int) -> int:
    a + b

fn main():
    print(cong(2, 3), Diem(x: 1, y: 2).tong())
    print([1, 2].map(x => x * 10))
```

Nhận xét:
- Khai báo hàm dùng `fn` và yêu cầu kiểu tham số.
- Hàm ẩn danh dùng cú pháp `x => expr`.
- Phương thức nhận `self` trong khối `impl`.

### 6. Xử lý lỗi và biến đổi dữ liệu

ViScript ưu tiên mô hình giá trị trả về `Result` thay cho ngoại lệ có thể bắt. Các mẫu comprehension của Python thường được thay bằng chuỗi phương thức.

```vis
fn nua(x: int) -> Result[int, str]:
    if x < 0:
        Err("âm")
    else:
        Ok(x // 2)

fn main():
    print([1, 2, 3, 4].filter(x => x > 2).map(x => x * x))
    match nua(-1):
        Ok(n): print(n)
        Err(e): print("lỗi: " + e)
    match nua(6):
        Ok(n): print("ok {n}")
        Err(e): print(e)
```

Nhận xét:
- Toán tử `?` có thể dùng để lan truyền lỗi `Result` trong hàm phù hợp.
- `//` là phép chia nguyên và chỉ áp dụng cho `int`; với số thực, cần dùng phép chia `/` kết hợp hàm làm tròn phù hợp từ thư viện chuẩn (ví dụ `math.floor(a / b)`).

## Sai khác quan trọng

Các khác biệt sau có tác động lớn đến tính đúng của chương trình khi chuyển từ Python sang ViScript:

1. **Kiểu tĩnh và chú thích bắt buộc ở tham số hàm**: hàm phải khai báo kiểu tham số; điều này giúp lỗi được phát hiện sớm hơn nhưng đòi hỏi mô tả kiểu rõ ràng.
2. **Không có truthiness ngầm**: các biểu thức như `if xs:` hay `if s:` không có nghĩa như Python. Cần viết điều kiện tường minh, ví dụ `if not xs.is_empty():`.
3. **Mô hình lỗi dựa trên `Result`**: không có `try/except`. Luồng lỗi nên được biểu diễn bằng `Ok`/`Err`, kết hợp `?` hoặc `match`.
4. **`panic` không phải ngoại lệ nghiệp vụ**: `panic` là bẫy dừng thực thi; lỗi dữ liệu hoặc lỗi có thể dự đoán nên trả về `Err`.
5. **Khác biệt về khoảng (`range`)**: `0..n` không bao gồm `n`; cần dùng `0..=n` khi muốn bao gồm biên trên.
6. **Khác biệt về phép chia**: `/` luôn trả số thực, còn `//` chỉ dùng cho số nguyên.
7. **Khác biệt API chuỗi và danh sách**: một số tên hàm đổi (`strip` -> `trim`, `startswith` -> `starts_with`); `join` thuộc về danh sách (`xs.join("-")`), không phải chuỗi.
8. **Khác biệt ở thao tác cập nhật**: với biến `let`, các thao tác tạo giá trị mới hoặc mẫu cập nhật cần tuân thủ quy tắc bất biến; không giả định mọi API đều cập nhật tại chỗ như Python.
9. **`zip` không giải nén bộ tự động trong `for`**: kết quả là danh sách lồng, nên cần truy cập theo chỉ số.
10. **So sánh với `None` và kiểm tra thành viên**: ưu tiên `==`, `match`, `??` cho `Option`; kiểm tra thành viên dùng `in`/`not in` hoặc các phương thức như `contains`/`has` tùy kiểu dữ liệu.

## Lộ trình chuyển đổi

Có thể áp dụng một lộ trình chuyển đổi theo các bước sau để giảm rủi ro sai khác ngữ nghĩa:

1. **Phân loại mã nguồn Python**: tách phần logic thuần (tính toán, biến đổi dữ liệu) khỏi phần phụ thuộc môi trường (I/O, hệ thống tệp, mạng).
2. **Xác định mô hình dữ liệu**: chuyển `dict`/`tuple`/đối tượng đơn giản sang `map`, `list`, `type`/`record` phù hợp; xác định rõ nơi cần `Option` (`T?`).
3. **Chuẩn hóa chữ ký hàm**: bổ sung kiểu cho tham số và kiểu trả về; quyết định hàm nào trả `Result` thay vì dựa vào ngoại lệ.
4. **Thay thế thành ngữ Python**: đổi comprehension sang `map`/`filter`/`flat_map`/`filter_map`; đổi `range`, `enumerate`, `zip` sang cú pháp/ phương thức tương ứng của ViScript.
5. **Loại bỏ truthiness và kiểm tra lại điều kiện**: rà soát mọi `if`, `while`, biểu thức điều kiện để bảo đảm dùng giá trị logic tường minh.
6. **Rà soát sai khác biên và API**: kiểm tra đặc biệt các điểm dễ lệch như `..`/`..=`, `/`/`//`, `get`/`get_or`, `join`, `split`/`splitn`, `replace`/`replace_n`.
7. **Chạy kiểm tra từng bước**: biên dịch/chạy các ví dụ nhỏ sau mỗi nhóm chuyển đổi để cô lập lỗi sớm, sau đó mới ghép thành chương trình lớn.

## Tham chiếu

Các trang sau bổ sung chi tiết cho từng nhóm chủ đề:

- [`xu-ly-ham.md`](xu-ly-ham.md): hàm, tham số, giá trị trả về, hàm ẩn danh.
- [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md): thao tác với danh sách.
- [`xu-ly-map-va-set.md`](xu-ly-map-va-set.md): ánh xạ và tập hợp.
- [`xu-ly-loi.md`](xu-ly-loi.md): mô hình `Result`, `Option`, và `panic`.
- [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md): kiểu dữ liệu, `match`, và mẫu.
- [`xu-ly-vong-lap.md`](xu-ly-vong-lap.md): vòng lặp và duyệt cấu trúc dữ liệu.

Khi cần đối chiếu với mã Python cũ, nên giữ bảng ánh xạ ở đầu tài liệu như một danh mục kiểm tra nhanh, sau đó xác nhận lại hành vi bằng ví dụ chạy được trong ViScript v0.24.0.
