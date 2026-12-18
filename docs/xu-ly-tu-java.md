<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn chuyển đổi từ Java sang ViScript

## Mục tiêu

Tài liệu này cung cấp một khung ánh xạ có hệ thống cho người đã quen Java khi tiếp cận ViScript v0.11.0. Trọng tâm là đối chiếu các khái niệm, cú pháp và thói quen lập trình phổ biến trong Java với các cấu trúc tương đương trong ViScript, đồng thời làm rõ những khác biệt ngữ nghĩa có thể dẫn đến sai lệch khi chuyển mã nguồn.

## Phạm vi

Tài liệu bao gồm các chủ đề cốt lõi: điểm vào chương trình, kiểu dữ liệu cơ bản, cấu trúc điều khiển, mô hình dữ liệu (`type`/`impl`/`trait`), tập hợp (`list`/`map`/`set`), khớp mẫu (`match`), xử lý lỗi bằng `Result`/`Option`, và lập trình bất đồng bộ cơ bản với `async`/`spawn`/`await`.

Tài liệu không nhằm thay thế tài liệu tham chiếu chi tiết của từng mô-đun chuẩn hay đặc tả ngôn ngữ. Các chủ đề chuyên sâu được dẫn chiếu ở mục [Tham chiếu](#tham-chiếu).

Các mô tả và ví dụ trong tài liệu phù hợp với ViScript v0.11.0.

## Ánh xạ khái niệm Java -> ViScript

Bảng sau tóm lược các tương ứng thường gặp. Những điểm khác biệt có hệ quả ngữ nghĩa sẽ được phân tích thêm ở mục [Sai khác quan trọng](#sai-khác-quan-trọng).

| Java | ViScript | Ghi chú |
|---|---|---|
| `class` / `record` | `type` + `impl Tên:` | Không có kế thừa lớp; phương thức nhận `self`. |
| `interface` | `trait` + `impl Trait for Kieu:` | Hỗ trợ đa hình thông qua `dyn Trait`. |
| `public static void main(String[] args)` | `fn main(argv: list[str])` | Tham số dòng lệnh nằm sau `--`; `argv[0]` không phải tên chương trình. |
| `String` / `int` / `double` / `boolean` / `null` | `str` / `int` / `float` / `bool` / `None` (`T?`) | Không có hệ hai kiểu nguyên thủy/bao như `int`/`Integer`. |
| `System.out.println(...)` | `print(...)` | Hỗ trợ nội suy chuỗi bằng `"{x}"`. |
| `List<T>` / `Map<K,V>` / `Set<T>` | `list[T]` / `{"a": 1}` / `set{1, 2}` | Kiểu generic viết bằng dấu ngoặc vuông. |
| `for` cổ điển / for-each / `while` | `for i in 0..=n` / `for x in xs` / `while` | `0..n` là nửa mở; `0..=n` gồm biên trên. |
| `switch` (kể cả pattern) | `match` | `match` trên `enum` yêu cầu vét cạn các nhánh; khi cần dùng `_`. |
| Exception (checked/unchecked) | `Result[T, E]` + `?` / `match` | `panic` là bẫy dừng thực thi, không phải ngoại lệ có thể bắt bằng `match`. |
| `Optional<T>` | `T?` / `Some` / `None` | `?.` và `??` chỉ áp dụng cho `Option`. |
| `StringBuilder` | `var s = ""; s += x` hoặc `xs.join(sep)` | `join` là phương thức của danh sách. |
| `<T extends X>` | `f[T]` hoặc ràng buộc `[T: Trait]` | Ràng buộc trait được kiểm tra tại điểm gọi; có thể nâng kiểu từ `T` có ràng buộc lên `dyn Trait`. |
| Lambda / Stream / `CompletableFuture` | `x => ...` / `map`-`filter` (đánh giá ngay) / `async fn` + `spawn`/`await` | Closure chỉ đọc biến được chụp, không ghi vào biến bên ngoài. |

## Ví dụ đối chiếu

Các ví dụ sau minh hoạ cách diễn đạt các mẫu Java phổ biến trong ViScript. Mỗi ví dụ có thể lưu vào tệp `.vis` và chạy bằng lệnh `vis run`.

### 1. Điểm vào chương trình, kiểu cơ bản và vòng lặp

Trong Java, `main` nhận mảng `String[] args` và thường có `args[0]` là tham số đầu tiên do người dùng truyền. Trong ViScript, `main` nhận `argv: list[str]`; các tham số nằm sau dấu `--` khi chạy bằng CLI, và không có tên chương trình ở vị trí đầu.

```python
fn main(argv: list[str]):
    print("n={argv.len()}", argv)
    let khong: int? = None
    print(khong ?? -1, true, 7.0 / 2.0, 7 // 2, 7 / 2)
    var tong = 0
    for i in 0..=3:
        tong += i
    for x in [10, 20]:
        tong += x
    var n = 0
    while n < 2:
        n += 1
    print(tong, n)
```

Nhận xét:
- `len(xs)` và `xs.len()` đều có thể dùng để lấy độ dài; cú pháp phương thức thường là lựa chọn tự nhiên khi viết theo phong cách chuỗi gọi.
- Phép chia `/` cho kết quả số thực (`7 / 2` cho `3.5`), trong khi `//` là phép chia nguyên (`7 // 2` cho `3`).
- Kiểu tùy chọn được biểu diễn bằng `T?`; giá trị vắng mặt là `None`.

### 2. `class`/`record`/`interface` và `type`/`impl`/`trait`

ViScript không có kế thừa lớp. Dữ liệu được mô tả bằng `type`, hành vi gắn với kiểu bằng `impl`, và giao diện trừu tượng được mô tả bằng `trait`. So sánh bằng `==` là so sánh theo giá trị.

```python
type Diem:
    x: int
    y: int

impl Diem:
    fn tong(self) -> int:
        self.x + self.y

trait Hien:
    fn mo_ta(self) -> str

impl Hien for Diem:
    fn mo_ta(self) -> str:
        "tổng {self.tong()}"

fn main():
    let d = Diem(x: 1, y: 2)
    print(d.tong(), d.mo_ta())
    print(d == Diem(x: 1, y: 2), "Java" == "Java", 1000 == 1000)
```

Nhận xét:
- Phương thức khai báo `self` nhưng không cần chú thích kiểu cho `self`.
- Không dùng `extends`; tái sử dụng hành vi bằng `trait` hoặc bằng cách bao hợp (composition).
- So sánh theo giá trị áp dụng cho các giá trị như bản ghi, chuỗi và danh sách; không có phân biệt `==` tham chiếu như với đối tượng Java.

### 3. Tập hợp, dựng chuỗi và ký tự

`list`, `map`, `set` là các giá trị ngôn ngữ. Với `list`, các thao tác thêm phần tử tuân theo ngữ nghĩa sao chép khi ghi: kết quả trả về là một danh sách mới; việc có cập nhật tại chỗ hay không phụ thuộc vào ràng buộc `var`/`let` của biến nhận kết quả.

```python
fn main():
    var sb = ""
    for x in ["a", "b"]:
        sb += x
    print(sb, ["a", "b"].join("-"))
    let m = {"a": 1}
    print(m.get("a"), m.get("z"), m.get_or("z", 99))
    print("Java".char_at(1) ?? "?", "Java".char_at(9) ?? "?")
    let xs = [1, 2]
    let ys = xs.push(3)
    print(xs, ys, [1000] == [1000], set{3, 1, 3})
    print([1, 2, 3, 4].stream().filter(x => x % 2 == 0).collect())
```

Nhận xét:
- `m.get(k)` trả về `Option`; `m.get_or(k, mac_dinh)` trả về giá trị đã mở gói theo mặc định.
- Không có kiểu `char[]` như Java. Ký tự đơn `'a'` có kiểu `char` và khác với chuỗi `str`; để lấy ký tự theo chỉ số từ chuỗi, dùng `s.char_at(i)` và kết quả là `str?`.
- `set{3, 1, 3}` khử trùng lặp phần tử.

### 4. `switch` và `match`

`match` trong ViScript yêu cầu vét cạn các trường hợp. Khi dựng một biến thể enum không có payload, có thể dùng dạng có định danh kiểu như `Mau.Do`; trong nhánh mẫu, tên biến thể được viết trực tiếp như `Do`. Biến thể có payload được khớp bằng mẫu như `Xanh(n)`.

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
    for m in [Mau.Do, Xanh(7), Mau.Vang]:
        print(ten(m))
    match 2:
        1: print("một")
        _: print("khác")
```

### 5. `Result`/`Option`, lambda và bất đồng bộ

ViScript dùng `Result[T, E]` để biểu diễn lỗi có thể xử lý và `Option` (`T?`) để biểu diễn sự vắng mặt của giá trị. Toán tử `?` chỉ dùng để lan truyền lỗi của `Result` trong hàm có kiểu trả về tương thích. Với bất đồng bộ, hàm `async` trả về tác vụ; `spawn` đưa tác vụ vào bộ lập lịch hợp tác và `await` lấy kết quả.

```python
fn nua(x: int) -> Result[int, str]:
    if x < 0:
        Err("âm")
    else:
        Ok(x // 2)

fn tang(x: int) -> Result[int, str]:
    let v = nua(x)?
    Ok(v + 1)

type User:
    ten: str

fn tim(x: int) -> User?:
    if x == 1: Some(User(ten: "An")) else: None

fn main():
    print(tang(6), tang(-1))
    print(tim(1)?.ten ?? "không có", tim(9)?.ten ?? "không có")
```

```python
async fn tang(x: int) -> int:
    x + 1

fn main():
    let t = tang(41)
    print("chưa chạy")
    let a = spawn tang(19)
    let b = spawn tang(39)
    print(await t, await a, await b)
```

Nhận xét:
- `?.` và `??` là công cụ làm việc với `Option`; `Result` cần được xử lý tường minh bằng `match` hoặc cơ chế `?`.
- `spawn` chấp nhận hàm/phương thức `async` hoặc closure/lambda nội tuyến phù hợp. Closure chỉ đọc các biến được chụp tại thời điểm tạo tác vụ.
- Lời gọi hàm `async` tạo tác vụ nhưng chưa thực thi thân hàm; việc thực thi diễn ra khi `await` hoặc khi tác vụ được lập lịch.

## Sai khác quan trọng

1. **Không có kế thừa lớp và không có phân cấp kiểu đối tượng kiểu Java.** ViScript dùng `type`/`impl` cho dữ liệu và hành vi, `trait` cho trừu tượng hóa. Tái sử dụng nên ưu tiên composition hoặc trait.
2. **So sánh bằng `==` là so sánh theo giá trị.** Với bản ghi, chuỗi, danh sách hay số lớn như `1000`, `==` so sánh giá trị. Không có mô hình `equals`/`hashCode` phải tự triển khai như Java, cũng không có hành vi "Integer cache" để suy luận.
3. **Phép chia `/` luôn cho kết quả số thực.** Biểu thức `7 / 2` cho `3.5`. Khi cần chia nguyên, dùng `7 // 2`.
4. **Chỉ số ngoài biên gây bẫy thời gian chạy.** Truy cập `xs[i]` ngoài phạm vi không trả về giá trị đặc biệt mà làm chương trình dừng với lỗi thời gian chạy; nếu cần xử lý an toàn, dùng `xs.get(i)` để nhận `Option`.
5. **`char` và `str` là hai kiểu khác nhau.** Ký tự `'a'` không tương đương chuỗi độ dài 1. Chỉ mục trực tiếp kiểu `s[i]` không phải cách lấy ký tự; dùng `s.char_at(i)`.
6. **`None`/`Option` không có "truthiness".** ViScript không suy diễn điều kiện từ danh sách rỗng, chuỗi rỗng hay `None`. Cần viết điều kiện rõ ràng và dùng `?.`/`??` cho `Option`.
7. **`panic`/bẫy không được bắt như ngoại lệ.** Các lỗi như `panic`, truy cập ngoài biên, hoặc truy cập khóa thiếu theo dạng gây bẫy sẽ chấm dứt luồng thực thi hiện tại; chúng không thay thế cho `Result`.
8. **`map.get` trả `Option`, không trả `null`.** Đây là khác biệt quan trọng so với `Map.get` của Java. Khi có giá trị mặc định, dùng `get_or`.
9. **Ngữ nghĩa COW với `list`.** Với ràng buộc `let`, thao tác như `push` tạo danh sách mới thay vì sửa trực tiếp giá trị cũ. Khi cần cập nhật biến, khai báo `var` và gán lại kết quả phù hợp.
10. **Ràng buộc generic được kiểm tra tại điểm gọi.** Tham số kiểu có ràng buộc trait (ví dụ `[T: Trait]`) được kiểm tra khi gọi; phương thức thuộc ràng buộc có thể gọi trên `T`, và có thể nâng `T` có ràng buộc lên `dyn Trait`.

## Lộ trình chuyển đổi

1. **Xác định biên giới chương trình và dữ liệu.** Bắt đầu từ hàm `main`, mô hình hóa đầu vào/đầu ra, sau đó chuyển các lớp dữ liệu Java (`class`/`record`) thành `type`.
2. **Tách hành vi khỏi phân cấp kế thừa.** Thay thế `extends`/`implements` bằng `impl` và `trait`. Với quan hệ "là một" không phù hợp, ưu tiên composition.
3. **Chuẩn hóa mô hình lỗi và giá trị vắng mặt.** Thay ngoại lệ nghiệp vụ bằng `Result[T, E]`; thay `null`/`Optional` bằng `T?` cùng `match`, `?.`, `??`.
4. **Chuyển cấu trúc điều khiển và tập hợp.** Thay vòng lặp/vòng stream Java bằng `for`/`while` hoặc các phương thức `map`/`filter`/`stream().collect()` của ViScript, chú ý khác biệt về chia số, chỉ số và ngữ nghĩa COW.
5. **Kiểm tra bằng công cụ ViScript.** Dùng `vis check` để kiểm tra tĩnh và `vis run <tep>.vis` để chạy thử từng ví dụ sau khi chuyển đổi.

## Tham chiếu

- [Kiểu dữ liệu và `match`](xu-ly-kieu-va-match.md)
- [Trait và đa hình](xu-ly-trait.md)
- [Generic](xu-ly-generic.md)
- [Xử lý lỗi](xu-ly-loi.md)
- [Bất đồng bộ](xu-ly-bat-dong-bo.md)
- [Danh sách](xu-ly-danh-sach.md)
- [Chuỗi](xu-ly-chuoi.md)
- [Map và Set](xu-ly-map-va-set.md)
- [Hàm và lambda](xu-ly-ham.md)
