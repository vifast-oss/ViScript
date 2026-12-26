<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn chuyển đổi từ Swift sang ViScript

## Mục tiêu

Tài liệu này nhằm hỗ trợ người lập trình đã quen với Swift (đặc biệt trong bối cảnh phát triển iOS/macOS) tiếp cận ViScript một cách có hệ thống. Nội dung tập trung vào việc đối chiếu khái niệm, cú pháp và hành vi thời gian chạy, qua đó giúp người đọc nhận diện những điểm tương đồng có thể tận dụng và những khác biệt cần điều chỉnh khi chuyển mã nguồn.

## Phạm vi

Tài liệu áp dụng cho ViScript v0.53.0 và các đặc điểm ngôn ngữ, thư viện chuẩn được mô tả trong bộ tài liệu đi kèm phiên bản này.

- Trọng tâm là ánh xạ từ các cấu trúc Swift phổ biến sang cấu trúc tương đương trong ViScript: biến, hàm, kiểu dữ liệu, điều khiển luồng, bộ sưu tập, xử lý lỗi và bất đồng bộ.
- Tài liệu không trình bày chi tiết về triển khai nội bộ của trình biên dịch hay máy ảo; các chủ đề chuyên sâu được dẫn chiếu đến tài liệu chuyên đề tương ứng.
- Các ví dụ trong tài liệu ưu tiên tính đúng đắn về cú pháp và ngữ nghĩa ở mức ngôn ngữ/thư viện chuẩn, không giả định thêm API hay công cụ ngoài phạm vi đã nêu.

## Ánh xạ khái niệm Swift -> ViScript

### 1. Tổng quan ánh xạ nhanh

| Swift | ViScript | Ghi chú |
|---|---|---|
| `let` / `var` | `let` / `var` | Cùng ý nghĩa cơ bản về ràng buộc/biến đổi; không dùng `mut`. |
| `func f(_ x: Int) -> Int` | `fn f(x: int) -> int` | Khai báo hàm dùng `fn`, kiểu viết thường. |
| `struct` / `class` | `type` + `impl` | Mô hình giá trị; không có kế thừa lớp. |
| `protocol` / `extension` | `trait` + `impl` | Không có extension; hành vi bổ sung biểu diễn bằng hàm tự do hoặc `impl`. |
| `enum` có associated values | `enum` + `match` | Đối sánh mẫu vét cạn. |
| `Optional<T>` / `T?` / `!` | `T?` (`Option`) | Không hỗ trợ force-unwrap `!`. |
| `if let Some(v) = o` | `if let Some(v) = o:` | Hỗ trợ ràng buộc theo mẫu trong điều kiện. |
| `Array` / `Dictionary` / `Set` | `list[T]` / `map[K,V]` / `set[T]` | Bộ sưu tập theo mô hình copy-on-write (COW). |
| `map` / `filter` / `flatMap` / `compactMap` | `.map` / `.filter` / `.flat_map` / `.filter_map` | `filter_map` nhận hàm trả về `Option`. |
| `String` / `Int` / `Double` / `Bool` / `Void` | `str` / `int` / `float` / `bool` / `()` | Tên kiểu cơ sở của ViScript. |
| `throws` / `try` / `try?` | `Result[T, E]` + `?` / `match` | `try!` không có tương đương an toàn; tình huống bất khả phục dùng `panic`/trap. |
| `async` / `await` / `Task` | `async fn` / `spawn` / `await` | Tác vụ bất đồng bộ được tạo bằng `spawn`. |
| `guard let` / `defer` | Không có `guard let`; có `defer <expr>` LIFO theo phạm vi lexical (từ `v0.13.0`, `ST-1370`) | `guard` thay bằng `if let`/`match` + trả về sớm; `defer` chỉ một biểu thức, snapshot lúc gặp, chạy cả khi trap/`panic` (từ `ST-1416`, giữ trap gốc); `Pending` chỉ treo nên không chạy. |
| `switch` | `match` | Bắt buộc vét cạn (trình biên dịch báo lỗi khi thiếu nhánh). |
| `"\(x)"` | `"{x}"` | Nội suy chuỗi dùng dấu ngoặc nhọn. |
| `s.count` / `s.utf8.count` | `s.len()` / `str.byte_len(s)` | `len()` tính theo scalar; `str.byte_len` tính theo byte UTF-8. |
| `7 / 2` (Int) | `7 / 2` cho kết quả `float`; `7 // 2` cho kết quả nguyên | Phép chia `/` luôn cho `float`. |
| `nil` | `None` | Giá trị vắng mặt của `Option`. |

### 2. Biến, hàm và vòng lặp

- `let` và `var` giữ nghĩa gần với Swift: `let` cho ràng buộc không đổi, `var` cho biến có thể gán lại.
- ViScript không có toán tử `++`/`--`; phép tăng cần viết tường minh, ví dụ `x += 1`.
- Cú pháp khoảng tương ứng: `0..<n` trong Swift tương ứng `0..n`; `0...n` tương ứng `0..=n`.
- Khác với phép chia số nguyên trong Swift, phép `/` trong ViScript luôn trả về `float`. Chia lấy phần nguyên sử dụng `//`.

### 3. Kiểu dữ liệu, trait và đa hình

- `struct` và `class` trong Swift được quy về `type` trong ViScript. Giá trị có ngữ nghĩa sao chép/theo giá trị; so sánh `==` dựa trên cấu trúc.
- ViScript không hỗ trợ kế thừa lớp. Việc chia sẻ hành vi được thực hiện thông qua `trait`, `impl` và hàm tự do.
- `protocol` tương ứng với `trait`. Đa hình thời gian chạy có thể biểu diễn qua `dyn Trait`.

### 4. Enum và đối sánh mẫu

- Enum trong ViScript có thể mang dữ liệu ở từng biến thể, tương tự enum có associated value trong Swift.
- Biểu thức `match` phải vét cạn toàn bộ trường hợp. Biến thể không mang dữ liệu được viết trực tiếp (`Mo`), biến thể mang dữ liệu được viết kèm mẫu (`Loi(m)`).

### 5. Bộ sưu tập và hàm bậc cao

- `list[T]` là cấu trúc copy-on-write. Thao tác như `xs.push(4)` trả về danh sách mới; chỉ biến khai báo bằng `var` mới được gán lại tại chỗ theo phong cách cập nhật biến.
- `map[K,V]` giữ thứ tự chèn. Các phương thức `m.keys()` và `m.values()` trả về danh sách.
- `flatMap` (nối mảng) trong Swift tương ứng với `.flat_map`; `compactMap` (lọc `nil`) tương ứng với `.filter_map` khi hàm ánh xạ trả về `Option`.

### 6. Option, Result và xử lý lỗi

- `T?` biểu diễn `Option`. Các toán tử `?.` và `??` áp dụng cho `Option`.
- Không có force-unwrap `!`. Khi cần khẳng định giá trị tồn tại, cần xử lý tường minh bằng `match` và quyết định hành vi lỗi (ví dụ `panic`) một cách có chủ đích.
- Mô hình `throws`/`try` của Swift được ánh xạ sang `Result[T, E]`, kết hợp toán tử `?` để lan truyền lỗi hoặc `match` để xử lý rõ ràng.
- Cú pháp `if let Some(v) = o:` cho phép rẽ nhánh khi có giá trị; nhánh `else` xử lý trường hợp `None`.

### 7. Bất đồng bộ

- Hàm bất đồng bộ được khai báo bằng `async fn`.
- Việc tạo tác vụ dùng `spawn f(...)`; việc chờ kết quả dùng `await`.
- Một lời gọi hàm `async` chưa được `spawn` hoặc `await` sẽ chưa thực thi thân hàm theo nghĩa thực thi tác vụ.

## Ví dụ đối chiếu

### Ví dụ 1: Biến, vòng lặp và phép chia

```python
fn main():
    let ten = "An"
    var tong = 0
    for i in 0..=3:
        tong += i
    var k = 0
    while k < 2:
        k += 1
    print("ten={ten} tong={tong} k={k}")
    print(7 / 2, 7 // 2, 7 % 2)
```

Nhận xét: ví dụ cho thấy cú pháp gán, vòng lặp khoảng, vòng lặp `while`, nội suy chuỗi và khác biệt giữa phép chia thực (`/`) với phép chia lấy phần nguyên (`//`).

### Ví dụ 2: `type`, `trait`, `impl` và đa hình `dyn`

```python
trait MoTa:
    fn mo_ta(self) -> str

type Diem:
    x: int
    y: int

impl MoTa for Diem:
    fn mo_ta(self) -> str:
        "({self.x},{self.y})"

fn dich(d: Diem, dx: int, dy: int) -> Diem:
    Diem(x: d.x + dx, y: d.y + dy)

fn main():
    let d = Diem(x: 1, y: 2)
    let e = dich(d, 1, 1)
    let m: dyn MoTa = e
    print(d.mo_ta(), m.mo_ta())
```

Nhận xét: thay cho cặp `struct`/`protocol` (hoặc kế thừa lớp), ViScript dùng `type` để mô tả dữ liệu và `trait` để mô tả hành vi. Hàm `dich` trả về giá trị mới, phản ánh cách làm việc theo mô hình giá trị.

### Ví dụ 3: Enum mang dữ liệu và `match` vét cạn

```python
enum Kq:
    Ok(int)
    Loi(str)

fn mo_ta(k: Kq) -> str:
    match k:
        Ok(n): "ok {n}"
        Loi(m): "lỗi {m}"

fn main():
    for k in [Kq.Ok(3), Kq.Loi("hỏng")]:
        print(mo_ta(k))
```

Nhận xét: mẫu đối sánh phải bao quát đủ các biến thể. Cách viết này tương ứng với `switch` trên enum có associated value trong Swift, nhưng quy tắc vét cạn được kiểm tra chặt.

### Ví dụ 4: Danh sách, ánh xạ, lọc và `flat_map`

```python
use std/list

fn main():
    let xs = [1, 2, 3]
    print(xs.map(x => x * 2).filter(x => x > 2))
    print(xs.flat_map(x => [x, -x]))
    let m = {"a": 1, "b": 2}
    print(m.keys(), m.values())
```

Nhận xét: các phép biến đổi bậc cao có cú pháp ngắn gọn. `flat_map` nối các danh sách con thành một danh sách kết quả; `map` giữ thứ tự chèn và cung cấp `keys()`/`values()`.

### Ví dụ 5: `Option`, `if let` và `Result`

```python
type User:
    ten: str

fn tim(x: int) -> User?:
    if x == 1: Some(User(ten: "An")) else: None

fn nua(x: int) -> Result[int, str]:
    if x < 0: Err("âm") else: Ok(x // 2)

fn main():
    let a: User? = tim(1)
    if let Some(u) = a:
        print(u.ten)
    else:
        print("không")
    print(tim(9)?.ten ?? "không")
    print(nua(6), nua(-1))
```

Nhận xét: ví dụ thể hiện ba cách xử lý giá trị có thể vắng mặt hoặc lỗi: rẽ nhánh bằng `if let`, dùng toán tử `?.`/`??`, và trả về/quan sát `Result`.

### Ví dụ 6: Tác vụ bất đồng bộ với `spawn` và `await`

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

Nhận xét: `spawn` tạo tác vụ từ lời gọi hàm bất đồng bộ; `await` nhận kết quả. Mô hình này thay cho cách dùng `Task` trong Swift ở mức khái niệm.

## Sai khác quan trọng

Các điểm sau thường gây lỗi khi chuyển mã từ Swift sang ViScript:

1. **Mô hình hướng đối tượng**: ViScript không có kế thừa lớp, không có `class` theo nghĩa tham chiếu kế thừa của Swift. `type` là kiểu dữ liệu theo mô hình giá trị; hành vi dùng `trait`/`impl`.
2. **Không có `guard`, `!`; `defer` khác Swift**: từ `v0.13.0` có `defer <expr>` LIFO theo phạm vi lexical nhưng chỉ một biểu thức, snapshot biến lúc gặp; từ `ST-1416` chạy cả khi trap/`panic` (giữ trap gốc), còn `Pending` chỉ treo nên không chạy. Luồng điều khiển dùng `if let`/`match` + trả về sớm; không có force-unwrap cho `Option`.
3. **Ngữ nghĩa chuỗi**: `s.len()` trả về số scalar; độ dài byte UTF-8 lấy bằng `str.byte_len(s)`. Chuỗi không hỗ trợ đánh chỉ số dạng `s[i]`; cần dùng `str.char_at(s, i)` hoặc `str.slice(s, start, end)` tùy mục đích.
4. **Phép chia số**: toán tử `/` luôn cho kết quả `float`. Với số nguyên, cần dùng `//` khi muốn chia lấy phần nguyên.
5. **Bộ sưu tập copy-on-write**: các thao tác cập nhật danh sách trả về giá trị mới. Khi dùng biến có thể đổi, cần gán lại kết quả nếu muốn cập nhật tại chỗ theo biến.
6. **Đối sánh mẫu vét cạn**: `match` phải bao phủ mọi trường hợp; thiếu nhánh sẽ bị trình biên dịch từ chối.
7. **Lỗi và tình huống bất khả phục**: `throws`/`try` không phải cơ chế của ViScript. Luồng lỗi dự kiến biểu diễn bằng `Result`; tình huống bất khả phục dùng `panic`/trap và không được xem là cơ chế xử lý lỗi thông thường.
8. **Bất đồng bộ cần được kích hoạt rõ ràng**: gọi hàm `async` chưa đi cùng `spawn`/`await` thì không nên giả định thân hàm đã chạy.
9. **Kiểu số thực**: `float` không thay thế kiểu thập phân chính xác cho tiền tệ. Với tính toán tiền, nên dùng số nguyên theo đơn vị nhỏ nhất.

## Lộ trình chuyển đổi

Khuyến nghị thực hiện chuyển đổi theo các bước sau để giảm rủi ro ngữ nghĩa:

1. **Phân loại mã nguồn Swift**: tách các phần mô hình dữ liệu (`struct`/`class`/`enum`), giao thức (`protocol`), xử lý lỗi (`throws`/`Result`), và bất đồng bộ (`async`/`Task`).
2. **Chuyển mô hình dữ liệu trước**: ánh xạ `struct`/`class` sang `type`; chuyển `protocol` sang `trait`; thay kế thừa bằng tổ hợp hàm tự do hoặc `impl`.
3. **Chuẩn hóa điều khiển luồng**: thay `guard`/`switch` bằng `if let`, `match` và trả về sớm; `defer <expr>` dùng cho dọn dẹp kể cả đường trap (chạy LIFO, giữ trap gốc; `Pending` chỉ treo nên không chạy); bảo đảm mọi `match` đều vét cạn.
4. **Chuyển Optional và lỗi**: thay `T?`/`nil`/`try` bằng `Option`/`None`/`Result`; loại bỏ mọi giả định force-unwrap.
5. **Chuyển bộ sưu tập và phép biến đổi**: ánh xạ `Array`/`Dictionary`/`Set` sang `list`/`map`/`set`; kiểm tra lại ngữ nghĩa COW và các phép `flat_map`/`filter_map`.
6. **Chuyển bất đồng bộ**: thay `Task`/`await` bằng `spawn`/`await`; kiểm tra điểm tạo tác vụ và điểm chờ kết quả.
7. **Kiểm thử theo hành vi**: ưu tiên kiểm thử các trường hợp biên đã khác với Swift, gồm chia số nguyên, độ dài chuỗi theo scalar/byte, cập nhật danh sách COW, và nhánh lỗi của `Result`.

## Tham chiếu

- [Kiểu dữ liệu và đối sánh mẫu](xu-ly-kieu-va-match.md)
- [Trait và đa hình](xu-ly-trait.md)
- [Xử lý lỗi](xu-ly-loi.md)
- [Danh sách và bộ sưu tập](xu-ly-danh-sach.md)
- [Bất đồng bộ](xu-ly-bat-dong-bo.md)
