<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển đổi từ Kotlin sang ViScript

## Mục tiêu

Tài liệu này hướng dẫn người lập trình đã quen với Kotlin tiếp cận ViScript một cách có hệ thống. Trọng tâm của tài liệu là ánh xạ các khái niệm ngôn ngữ quen thuộc trong Kotlin sang cấu trúc tương ứng trong ViScript, đồng thời làm rõ những khác biệt ngữ nghĩa có thể dẫn đến sai sót khi chuyển đổi mã nguồn.

## Phạm vi

Tài liệu áp dụng cho ViScript phiên bản 0.8.0 và bao gồm các chủ đề cốt lõi của ngôn ngữ:

- Khai báo biến, hàm, vòng lặp và biểu thức lambda.
- Kiểu dữ liệu do người dùng định nghĩa (`type`, `enum`), phương thức (`impl`) và giao diện (`trait`).
- Cấu trúc dữ liệu `list`, `map`, `set` và mô hình sao chép khi ghi (copy-on-write, COW).
- Đối sánh mẫu bằng `match`.
- Mô hình giá trị có thể vắng mặt (`Option`) và mô hình lỗi (`Result`).
- Bất đồng bộ với `async fn`, `spawn` và `await`.

Tài liệu không nhằm thay thế các tài liệu chuyên đề. Các chủ đề chuyên sâu được dẫn chiếu ở mục [Tham chiếu](#tham-chiếu).

## Ánh xạ khái niệm Kotlin -> ViScript

Bảng sau tóm lược sự tương ứng ở mức khái niệm. Các dòng có dấu "không có" biểu thị điểm khác biệt cần được xử lý bằng cơ chế khác của ViScript.

| Kotlin | ViScript | Ghi chú ngữ nghĩa |
|---|---|---|
| `val` / `var`; `fun f(): T` | `let` / `var`; `fn f() -> T` | `let` không cho phép gán lại. |
| `data class` / `class` | `type` + `impl Ten:` (`self`) | Không có kế thừa; so sánh `==` theo giá trị. |
| `interface` / `sealed class` | `trait` + `impl Trait for Kieu:` (`dyn Trait`) / `enum` | `enum` biểu diễn biến thể đóng; `trait` biểu diễn hành vi. |
| `List` / `Map` / `Set` | `list[T]` / `map` / `set[T]` | Literal: `[...]`, `{"a": 1}`, `set{...}`. |
| `when` | `match` | `match` phải vét cạn; thiếu nhánh gây lỗi kiểm tra `VS0402`. |
| `T?` / `?.` / `?:` / `!!` | `T?` (`Option`) / `?.` / `??` | Không có `!!`; `?.` và `??` chỉ áp dụng cho `Option`. |
| `try` / `catch` / exception | `Result[T, E]` + `?` / `match` | `panic` là trap, không bắt bằng `match`. |
| `object` / companion object | Biến/hàm ở cấp mô-đun; hàm liên kết `Ten.goc()` | Không có đối tượng singleton đặc biệt của ngôn ngữ. |
| `suspend` / coroutine | `async fn` + `spawn f(...)` / `await` | Gọi hàm `async` mà chưa `spawn`/`await` thì thân chưa chạy. |
| `map` / `filter` / `flatMap` / `mapNotNull` | `.map` / `.filter` / `.flat_map` / `.filter_map` | `.flat_map` trả `list`; `.filter_map` nhận callback trả `Option` và trả `list`. |
| Lambda `{ it * 2 }` | `x => x * 2` | Không có `it` ngầm; tham số phải được đặt tên. |
| `for` / `while` | `for x in xs`, `0..n` / `0..=n`, `while` | Cú pháp duyệt và khoảng tường minh. |
| `"$x"`, `"${f()}"` | `"{x}"`, `"{f()}"` | Nội suy chuỗi dùng dấu ngoặc nhọn. |
| `String` / `Int` / `Double` / `Boolean` / `Unit` | `str` / `int` / `float` / `bool` / `()` | Không có `Long` riêng; `int`/`float` là kiểu số chính. |

## Ví dụ đối chiếu

### 1. Biến, hàm và vòng lặp

Trong ViScript, `let` biểu thị ràng buộc không gán lại; gán lại cho `let` bị từ chối ở pha kiểm tra (`VS0413`). Lambda không có tham số ngầm `it`. Phép chia `/` cho số trả kết quả `float`, trong khi `//` là phép chia lấy phần nguyên.

```python
fn main():
    let ten = "An"
    let n: int = 7
    var tong = 0
    for i in 0..=3:
        tong += i
    var k = 0
    while k < 2:
        k += 1
    print("ten={ten} tong={tong} k={k}")
    print(n / 2, n // 2, 7.0 / 2.0)
```

Quan sát:
- `val` trong Kotlin tương ứng với `let` trong ViScript.
- `7 / 2` cho `3.5` (kiểu `float`), còn `7 // 2` cho `3`.
- Biến đếm hoặc biến tích lũy cần dùng `var`.

### 2. Kiểu dữ liệu, phương thức và giao diện

`data class` của Kotlin thường được ánh xạ sang `type` kết hợp `impl`. ViScript không có cơ chế `copy(...)`; để tạo giá trị mới từ giá trị cũ, cần dựng tường minh một giá trị mới. Giao diện được mô tả bằng `trait` và cài đặt bằng `impl Trait for Kieu:`; đa hình động dùng `dyn Trait`.

```python
type Diem:
    x: int
    y: int

trait Hien:
    fn mo_ta(self) -> str

impl Hien for Diem:
    fn mo_ta(self) -> str:
        "({self.x},{self.y})"

fn main():
    let d = Diem(x: 1, y: 2)
    let e = Diem(x: 3, y: d.y)
    let h: dyn Hien = d
    print(d == e, h.mo_ta(), e.x)
```

Quan sát:
- Không có kế thừa lớp; hành vi được chia sẻ qua `trait`.
- Không có extension function; nên dùng hàm tự do hoặc phương thức trong `impl`.
- So sánh `==` thực hiện theo giá trị.

### 3. Cấu trúc dữ liệu và mô hình COW

`list` trong ViScript là giá trị bất biến theo mô hình COW. Các phép biến đổi trả về giá trị mới; giá trị gốc không đổi. Với biến `var`, một số dạng gọi như `xs.push(v)` có thể cập nhật tại chỗ theo ngữ nghĩa của biến đó, nhưng điều này cần được phân biệt với các phép biến đổi trả giá trị mới nói chung. `map.get(k)` trả `Option`, còn `set{...}` giữ thứ tự chèn và loại bỏ phần tử trùng.

```python
enum Trang:
    Mo
    Dong
    Loi(int)

fn ten(t: Trang) -> str:
    match t:
        Mo: "mở"
        Dong: "đóng"
        Loi(n): "lỗi {n}"

fn main():
    let xs = [1, 2, 3]
    let ys = xs.push(4)
    let m = {"a": 1}
    print(xs, ys, m.get("a") ?? 0, set{1, 1, 2}, ten(Trang.Mo), ten(Loi(7)))
```

Quan sát:
- `xs` vẫn giữ giá trị ban đầu sau khi tạo `ys`.
- `m.get("a")` trả `Option`; có thể dùng `??` để cung cấp giá trị mặc định.
- `set{1, 1, 2}` cho kết quả chỉ chứa mỗi phần tử một lần theo thứ tự chèn.

### 4. Đối sánh mẫu với `match`

`match` trong ViScript yêu cầu vét cạn các khả năng. Khi mẫu có thể còn trường hợp ngoài các nhánh liệt kê, cần có nhánh mặc định `_`. Với biến thể enum không có dữ liệu, cách dựng dùng dạng `Trang.Mo`, còn trong mẫu có thể viết `Mo`.

```python
enum Mau:
    Do
    Xanh(int)

fn ten(m: Mau) -> str:
    match m:
        Do: "đỏ"
        Xanh(n): "xanh {n}"

fn main():
    for m in [Mau.Do, Xanh(7)]:
        print(ten(m))
    match 2:
        1: print("một")
        _: print("khác")
```

### 5. `Option`, `Result` và lambda

Kiểu `T?` trong ViScript là `Option`. Toán tử `?.` và `??` chỉ dùng với `Option`. Không có toán tử `!!`; khi cần buộc lấy giá trị, cách viết tường minh là đối sánh `match` rồi `panic` nếu thiếu. Lỗi nghiệp vụ nên được mô hình hóa bằng `Result[T, E]`; toán tử `?` lan truyền nhánh `Err`.

```python
type User:
    ten: str

fn tim(x: int) -> User?:
    if x == 1: Some(User(ten: "An")) else: None

fn nua(x: int) -> Result[int, str]:
    if x < 0: Err("âm") else: Ok(x // 2)

fn bat_buoc(u: User?) -> str:
    match u:
        Some(v): v.ten
        None: panic("!! trên None")

fn main():
    print(tim(1)?.ten ?? "không có", tim(9)?.ten ?? "không có")
    print(nua(6), nua(-1))
    print(bat_buoc(tim(1)))
```

### 6. Bất đồng bộ

Hàm bất đồng bộ được khai báo bằng `async fn`. Lời gọi hàm `async` chưa thực thi thân hàm cho đến khi được `spawn` và được `await`. `spawn` tạo tác vụ; `await` là điểm chờ kết quả.

```python
async fn tang(x: int) -> int:
    x + 1

fn main():
    let xs = [1, 2, 3, 4]
    print(xs.map(x => x * 2).filter(x => x > 4))
    let a = spawn tang(19)
    let b = spawn tang(39)
    print(await a, await b)
```

Quan sát:
- `suspend fun` trong Kotlin tương ứng với `async fn` trong ViScript.
- `launch`/`async` trong mô hình coroutine của Kotlin có thể được ánh xạ khái niệm sang `spawn`, nhưng ngữ nghĩa thực thi cần được hiểu theo mô hình của ViScript.
- Lambda truyền vào `.map`/`.filter` phải đặt tên tham số.

## Sai khác quan trọng

Các điểm sau là nguồn sai lệch phổ biến khi chuyển mã từ Kotlin sang ViScript:

1. **Không có `!!`**: ViScript không cung cấp toán tử ép giải gói bắt buộc. Cần dùng `match` kết hợp `panic`, hoặc dùng `??` để cung cấp giá trị mặc định.
2. **Không có `copy()`**: giá trị mới phải được dựng tường minh từ các trường cần giữ hoặc cần thay đổi.
3. **Không có extension function**: hành vi bổ sung nên được biểu diễn bằng hàm tự do hoặc phương thức trong `impl`.
4. **`match` phải vét cạn**: thiếu nhánh gây lỗi kiểm tra `VS0402`; nhánh `_` dùng làm trường hợp mặc định.
5. **`list`/`map`/`set` là giá trị COW**: phép biến đổi trả về giá trị mới; cần gán lại kết quả nếu muốn sử dụng giá trị đã cập nhật.
6. **`Option` và `Result` là mô hình tường minh**: không dùng ngoại lệ để điều khiển luồng nghiệp vụ thông thường; `panic` là trap và không được bắt bằng `match`.
7. **Hàm `async` chưa chạy khi mới gọi**: thân hàm chỉ được thực thi khi đi qua `spawn`/`await`.
8. **Ngữ nghĩa số và lambda khác với Kotlin**: `/` cho kết quả `float`, `//` cho chia lấy phần nguyên; không có `it` ngầm trong lambda.
9. **Một số tên kiểu/khái niệm không tương ứng một-một**: `Unit` tương ứng `()`, `Int`/`Double` tương ứng `int`/`float`, và không có `Long` riêng.

## Lộ trình chuyển đổi

Quy trình chuyển đổi dưới đây ưu tiên tính đúng đắn ngữ nghĩa trước khi tối ưu cấu trúc mã:

1. **Chuẩn hóa mô hình dữ liệu**: chuyển `data class` sang `type`; chuyển `interface`/`sealed class` sang `trait`/`enum`; loại bỏ phụ thuộc vào kế thừa và `copy()`.
2. **Thay thế xử lý null và ngoại lệ**: chuyển `T?`/`?.`/`?:`/`!!` sang `Option` với `?.`/`??` hoặc `match`; chuyển luồng ngoại lệ sang `Result` và toán tử `?`.
3. **Viết lại vòng lặp và biến đổi dãy**: thay `it` ngầm bằng tham số có tên; chuyển `mapNotNull` sang `.filter_map(...)` với callback trả `Option`; kiểm tra lại ngữ nghĩa COW khi cập nhật `list`/`map`/`set`.
4. **Chuyển mô hình bất đồng bộ**: ánh xạ `suspend` sang `async fn`, điều phối thực thi bằng `spawn`/`await`, và bảo đảm mọi lời gọi `async` được chờ đúng điểm.
5. **Kiểm chứng bằng biên dịch và kiểm thử**: chạy kiểm tra của dự án và bổ sung ca kiểm thử cho các nhánh `None`/`Err`, các nhánh `match`, và các đường bất đồng bộ.

## Tham chiếu

- [Kiểu dữ liệu và match](xu-ly-kieu-va-match.md)
- [Trait và đa hình](xu-ly-trait.md)
- [Xử lý lỗi](xu-ly-loi.md)
- [Bất đồng bộ](xu-ly-bat-dong-bo.md)
- [Xử lý danh sách](xu-ly-danh-sach.md)
- [Xử lý map và set](xu-ly-map-va-set.md)
- [Hàm và lambda](xu-ly-ham-va-lambda.md)
