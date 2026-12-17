<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chuyển từ C# sang ViScript

Tài liệu này hướng dẫn người đã quen C#/.NET tiếp cận ViScript theo cách đối chiếu khái niệm. Nội dung được kiểm đối với ViScript `v0.8.0`.

## Mục tiêu

- Cung cấp một ánh xạ có hệ thống giữa các cấu trúc thường gặp trong C# và các cấu trúc tương ứng trong ViScript.
- Làm rõ những khác biệt ngữ nghĩa có khả năng gây lỗi khi chuyển mã hoặc chuyển thói quen lập trình.
- Đề xuất một lộ trình chuyển đổi theo từng bước, ưu tiên các quyết định về mô hình dữ liệu, xử lý lỗi và biên dịch.

## Phạm vi

Tài liệu tập trung vào các chủ đề thường gặp khi chuyển từ C# sang ViScript:

- biến, hàm, điều khiển luồng;
- kiểu dữ liệu, bản ghi, `enum`, `trait` và đa hình;
- tập hợp dữ liệu và các phép biến đổi tương tự LINQ;
- giá trị có thể vắng mặt (`Option`) và xử lý lỗi (`Result`);
- bất đồng bộ với `async`, `spawn` và `await`.

Tài liệu không thay thế đặc tả ngôn ngữ hay tài liệu tham chiếu thư viện chuẩn. Các chủ đề chi tiết nên tham khảo thêm tại các tài liệu chuyên đề được liệt kê ở mục [Tham chiếu](#tham-chiếu).

## Ánh xạ khái niệm C# -> ViScript

### 1. Cú pháp và kiểu cơ bản

| C# | ViScript | Ghi chú |
|---|---|---|
| `var x = 1;` / `int x` | `let x = 1` | `let` tạo ràng buộc bất biến; muốn gán lại cần dùng `var`. |
| `string` / `int` / `double` / `bool` / `void` | `str` / `int` / `float` / `bool` / `()` | Tên kiểu cơ bản khác với C#. |
| `$"{x}"` | `"{x}"` | ViScript dùng nội suy chuỗi bằng cú pháp `{...}`. |
| `x++` / `x--` | `x += 1` / `x -= 1` | ViScript không có toán tử tăng/giảm hậu tố. |
| `7 / 2` (số nguyên) cho kết quả `3` | `7 / 2` cho kết quả `3.5` (float); `7 // 2` cho `3` | Phép `/` luôn trả `float`; phép chia nguyên dùng `//`. |
| `s.Length` | `s.len()` | `s.len()` đếm số scalar Unicode; độ dài byte dùng `str.byte_len(s)`. |
| `null` | `None` | Giá trị vắng mặt được biểu diễn bằng `Option`. |

### 2. Mô hình dữ liệu và trừu tượng hóa

| C# | ViScript | Ghi chú |
|---|---|---|
| `record R(int X)` / `class` | `type R:` + `impl R:` | Bản ghi chỉ chứa trường dữ liệu; hành vi đặt trong `impl`. |
| Property `{ get; set; }` / field | Trường của bản ghi | Không có property accessor, không có `private`/`static` field theo mô hình C#. |
| So sánh tham chiếu hoặc theo quy ước kiểu | `==` so sánh theo cấu trúc | Giá trị bằng nhau khi các trường tương ứng bằng nhau. |
| `interface` / lớp trừu tượng | `trait` + `impl Trait for K:` | Đa hình hành vi thông qua `trait`. |
| Đa hình qua kế thừa lớp | `dyn Trait` | Không có kế thừa lớp; đối tượng đa hình dùng `dyn Trait`. |
| `using` / namespace | `use std/<module>` / module `pub` | Hệ mô-đun và nhập khẩu khác với C#. |

### 3. Tập hợp và biến đổi dữ liệu

| C# | ViScript | Ghi chú |
|---|---|---|
| `List<T>` / `Dictionary<K,V>` / `HashSet<T>` | `list[T]` / `map[K,V]` / `set[T]` | Kiểu tập hợp tích hợp sẵn. |
| LINQ `Select` / `Where` / `SelectMany` / `OrderBy` | `.map` / `.filter` / `.flat_map` / `.sort_by` hoặc `list.*` | Có cả phương thức trên giá trị và hàm mô-đun `std/list`. |
| `GroupBy` / `First` | `group_by` / `first()` | `first()` trả `Option`. |
| `foreach (var x in xs)` | `for x in xs` | Duyệt danh sách/chuỗi lặp được. |
| Duyệt dictionary | `for (k, v) in m` | `map` giữ thứ tự chèn. |
| LINQ query syntax (`from ... select ...`) | Không hỗ trợ | Dùng biểu thức gọi hàm/phương thức. |

### 4. Giá trị vắng mặt, lỗi và bất đồng bộ

| C# | ViScript | Ghi chú |
|---|---|---|
| `T?` + toán tử `!` | `T?` (`Option`) | Không có toán tử `!` để ép bỏ null; dùng `match`/`??`. |
| `x?.Y ?? z` | `x?.y ?? z` | Áp dụng cho `Option`. |
| `try` / `catch` / `finally` | `Result[T, E]` + `match` / `?` | Lỗi dự kiến được mô hình hóa bằng `Result`; không có `finally`. |
| Exception thời gian chạy | `panic` (trap) | `panic` là trap, không được bắt bằng `match`. |
| `async Task<T>` / `await` | `async fn` + `spawn f(...)` / `await` | Hàm `async` trả giá trị chờ; cần `spawn`/`await` để thực thi. |
| `switch` expression | `match` | `match` phải vét cạn các nhánh. |

## Ví dụ đối chiếu

### Ví dụ 1: Biến, hàm và vòng lặp

Điểm cần quan sát: `let` bất biến, `var` cho phép gán lại; không có `++/--`; phạm vi `0..=3` là phạm vi đóng; phép chia `/` và `//` khác nhau về ngữ nghĩa.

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

### Ví dụ 2: Bản ghi và phương thức (`type`/`impl`)

Điểm cần quan sát: bản ghi chỉ khai báo trường; phương thức được định nghĩa trong `impl`; so sánh `==` theo cấu trúc; không có cú pháp sao chép theo kiểu `with` của C# record, nên cần dựng giá trị mới tường minh.

```python
type Diem:
    x: int
    y: int

impl Diem:
    fn mo_ta(self) -> str:
        "({self.x},{self.y})"

fn main():
    let a = Diem(x: 1, y: 2)
    let b = Diem(x: 1, y: 2)
    let c = Diem(x: b.x, y: 3)
    print(a == b, a.mo_ta(), c.mo_ta())
```

### Ví dụ 3: `trait` và đa hình

Điểm cần quan sát: `trait` đóng vai trò tương tự interface; hiện thực hóa bằng `impl Trait for Type`; đa hình động dùng `dyn Trait`.

```python
trait Hinh:
    fn dien_tich(self) -> float

type Vuong:
    canh: float

impl Hinh for Vuong:
    fn dien_tich(self) -> float:
        self.canh * self.canh

fn main():
    let h: dyn Hinh = Vuong(canh: 2.0)
    print(h.dien_tich())
```

### Ví dụ 4: Tập hợp và biến đổi dữ liệu

Điểm cần quan sát: danh sách có phương thức biến đổi kiểu hàm bậc cao; `list.sort_by` thuộc `std/list`; `first()` trả `Option`, nên có thể kết hợp với `?.` và `??`; `map` duyệt bằng cặp `(k, v)`.

```python
use std/list

type Nv:
    ten: str
    luong: int

fn main():
    let ds = [Nv(ten: "An", luong: 30), Nv(ten: "Bình", luong: 50), Nv(ten: "Chi", luong: 40)]
    let ten = ds.filter(n => n.luong >= 40).map(n => n.ten)
    let sap = list.sort_by(ds, n => n.luong)
    print(ten, sap.first()?.ten ?? "?")
    let m = {"a": 1, "b": 2}
    for (k, v) in m:
        print(k, v)
```

### Ví dụ 5: `Option`, `Result` và `panic`

Điểm cần quan sát: giá trị có thể thiếu được biểu diễn bằng `Option`; lỗi dự kiến được biểu diễn bằng `Result`; `panic` dùng cho tình huống không thể tiếp tục hợp lệ và không phải cơ chế bắt lỗi như exception.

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
        None: panic("null!")

fn main():
    print(tim(1)?.ten ?? "không có", tim(9)?.ten ?? "không có")
    print(nua(6), nua(-1))
    print(bat_buoc(tim(1)))
```

### Ví dụ 6: Bất đồng bộ

Điểm cần quan sát: lời gọi hàm `async` chưa tự thực thi theo mô hình scheduler của C#; cần `spawn` để tạo tác vụ và `await` để nhận kết quả.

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

## Sai khác quan trọng

1. **Mô hình hướng đối tượng khác biệt căn bản.** ViScript không có kế thừa lớp, không có property accessor và không có trường `private`/`static` theo phong cách C#. Thiết kế nên dựa trên bản ghi (`type`), `impl`, `trait` và hàm tự do.
2. **Tính bất biến là mặc định.** `let` không cho gán lại; `var` mới cho phép thay đổi. Điều này ảnh hưởng trực tiếp đến cách viết vòng lặp và cập nhật trạng thái.
3. **Ngữ nghĩa số học khác với C# số nguyên.** Phép `/` luôn cho `float`; phép chia nguyên phải dùng `//`. Đây là điểm dễ gây sai lệch khi chuyển mã tính toán.
4. **Chuỗi được tính theo scalar Unicode.** `s.len()` đếm scalar Unicode, không phải byte; khi cần kích thước byte phải dùng `str.byte_len(s)`.
5. **`null` không tồn tại như trong C#.** Giá trị có thể vắng mặt phải dùng `Option` (`Some`/`None`). Toán tử `?.` và `??` chỉ áp dụng cho `Option`, và không có toán tử `!`.
6. **Lỗi dự kiến không dùng exception.** ViScript dùng `Result[T, E]` cùng `match` hoặc `?`. `panic` là trap cho lỗi nghiêm trọng/vi phạm bất biến, không phải cơ chế xử lý nghiệp vụ thông thường.
7. **Tập hợp có ngữ nghĩa copy-on-write (COW).** Với danh sách, thao tác như `push` trả về bản mới; nếu muốn cập nhật tại chỗ theo biến, cần dùng `var` và gán lại một cách tường minh.
8. **`match` phải vét cạn.** Trình biên dịch yêu cầu xử lý đủ các nhánh, giúp giảm bỏ sót trường hợp so với một số kiểu `switch` thông thường.
9. **Không có `decimal` tích hợp.** Khi cần độ chính xác tiền tệ, nên biểu diễn bằng số nguyên ở đơn vị nhỏ nhất (ví dụ: đồng/xu) hoặc cân nhắc `float` nếu chấp nhận sai số.
10. **Bất đồng bộ cần được kích hoạt tường minh.** Gọi hàm `async` nhưng không `spawn`/`await` sẽ không cho kết quả thực thi như kỳ vọng của người quen mô hình `Task` trong C#.

## Lộ trình chuyển đổi

1. **Phân loại dữ liệu và hành vi.** Chuyển `class`/`record` trong C# thành `type` cho dữ liệu; chuyển phương thức liên quan thành `impl`; chuyển giao diện thành `trait`.
2. **Rà soát tính biến thiên.** Xác định biến nào thực sự cần thay đổi để dùng `var`; mặc định còn lại dùng `let`.
3. **Chuẩn hóa mô hình thiếu dữ liệu và lỗi.** Thay `null`, `Nullable<T>` và exception nghiệp vụ bằng `Option`/`Result`; xác định rõ chỗ nào thực sự cần `panic`.
4. **Chuyển các phép biến đổi tập hợp.** Ánh xạ LINQ sang `.map`/`.filter`/`.flat_map`/`.sort_by` hoặc các hàm trong `std/list`; kiểm tra lại các chỗ phụ thuộc vào tính thay đổi tại chỗ.
5. **Kiểm tra ngữ nghĩa số học và chuỗi.** Đặc biệt rà các phép chia số nguyên, so sánh độ dài chuỗi, và các giả định dựa trên byte.
6. **Chuyển bất đồng bộ ở mức tối thiểu.** Bắt đầu từ các hàm `async` độc lập, dùng `spawn`/`await` rõ ràng; chỉ mở rộng mức song song sau khi đã xác nhận luồng dữ liệu.
7. **Biên dịch và chạy kiểm thử.** Sử dụng `vis check` để phát hiện sai khác kiểu/cú pháp sớm, sau đó chạy `vis test` hoặc `vis run` với các ca kiểm thử tương đương hành vi C# gốc.

## Tham chiếu

- [Kiểu dữ liệu và `match`](xu-ly-kieu-va-match.md)
- [Trait và đa hình](xu-ly-trait.md)
- [Xử lý lỗi với `Option` và `Result`](xu-ly-loi.md)
- [Danh sách](xu-ly-danh-sach.md)
- [Map và Set](xu-ly-map-va-set.md)
- [Bất đồng bộ](xu-ly-bat-dong-bo.md)
- [Thư viện chuẩn](thu-vien-chuan.md)
- [Tổng quan cú pháp và ngữ nghĩa](tong-quan-cu-phap.md)
