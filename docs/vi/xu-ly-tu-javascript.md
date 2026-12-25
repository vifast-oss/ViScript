<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn chuyển đổi từ JavaScript/TypeScript sang ViScript

Tài liệu này trình bày sự đối chiếu có hệ thống giữa các khái niệm quen thuộc trong JavaScript/TypeScript và các cấu trúc tương ứng trong ViScript phiên bản 0.23.0. Mục đích của tài liệu là hỗ trợ người đã có nền tảng JavaScript/TypeScript thiết lập mô hình tư duy phù hợp khi chuyển sang ViScript, thay vì học lại ngôn ngữ từ đầu.

## Mục tiêu

- Cung cấp bảng ánh xạ khái niệm giữa JavaScript/TypeScript và ViScript ở mức đủ để đọc, viết và rà soát mã ViScript cơ bản.
- Làm rõ những khác biệt ngữ nghĩa có khả năng gây lỗi khi người lập trình mang thói quen JavaScript/TypeScript sang ViScript.
- Đề xuất một lộ trình chuyển đổi theo từng bước, ưu tiên các thay đổi có tác động lớn đến tính đúng của chương trình.

## Phạm vi

- Tài liệu áp dụng cho ViScript 0.23.0.
- Tài liệu giả định người đọc đã hiểu các khái niệm cơ bản của JavaScript/TypeScript như biến, hàm, mảng, đối tượng, `Promise`, và xử lý ngoại lệ.
- Tài liệu không đi sâu vào đặc tả đầy đủ của từng tính năng; các chủ đề chi tiết được dẫn chiếu ở mục [Tham chiếu](#tham-chiếu).
- Các ví dụ ViScript trong tài liệu chỉ sử dụng cú pháp ngôn ngữ và các mô-đun thư viện chuẩn được minh họa (`std/list`, `std/json`, `std/time`) cùng các hành vi đã được mô tả.

## Ánh xạ khái niệm JavaScript/TypeScript -> ViScript

### Biến, kiểu và giá trị

| JavaScript/TypeScript | ViScript | Ghi chú ngữ nghĩa |
|---|---|---|
| `let` / `const` (biến cục bộ) | `let` (bất biến), `var` (cho phép gán lại) | `let` không cho gán lại; `var` mới cho phép cập nhật. |
| `const` cấp mô-đun | `const TEN: Kieu = ...` | `const` chỉ dùng ở cấp tệp và phải có chú thích kiểu. |
| `number` / `string` / `boolean` | `int` / `float` / `str` / `bool` | Hệ kiểu tường minh hơn; không có kiểu số chung như JavaScript. |
| `null` / `undefined` | `None` và kiểu tùy chọn `T?` | Giá trị vắng mặt được biểu diễn bằng `Option` (`Some`/`None`). |
| `===` / `!==` | `==` / `!=` | Không có toán tử `===`; ViScript dùng `==` cho so sánh bằng. |
| Template string `` `${x}` `` | Nội suy chuỗi `"{x}"` | Nội suy dùng dấu ngoặc nhọn trong chuỗi. |
| Truthiness (`if (xs.length)`) | Điều kiện phải là `bool` | Không có truthiness; cần viết điều kiện boolean rõ ràng. |

### Điều khiển luồng, hàm và kiểu dữ liệu

| JavaScript/TypeScript | ViScript | Ghi chú ngữ nghĩa |
|---|---|---|
| `x => x * 2` | `x => x * 2` hoặc `(x: int) => x * 2` | Lambda có thể cần chú thích kiểu khi gán vào biến hoặc khi ngữ cảnh chưa đủ để suy luận. |
| `(a, b) => a + b` | `(a, b) => a + b` | Nhiều tham số đặt trong ngoặc. |
| `for (const x of xs)` | `for x in xs` | Duyệt phần tử theo trình tự. |
| `for (let i=0; i<n; i++)` | `for i in 0..n` | `0..n` là nửa khoảng mở ở đầu phải. |
| `switch` | `match` | `match` phải vét cạn các nhánh; không có fallthrough. |
| `class A { ... }` | `type A:` + `impl A:` | Không có kế thừa lớp; dùng `type`/`record` và `impl`. |
| `this` | `self` | Tên tham chiếu bản thân trong phương thức là `self`. |
| `extends` / kế thừa | Không hỗ trợ | Có thể dùng trait và đối tượng trait động (`dyn Trait`) khi cần đa hình. |

### Cấu trúc dữ liệu, lỗi và bất đồng bộ

| JavaScript/TypeScript | ViScript | Ghi chú ngữ nghĩa |
|---|---|---|
| `arr.map/filter/reduce` | `xs.map/filter`; `list.reduce(xs, init, f)` | `map`/`filter` là phương thức; `reduce` là hàm trong `std/list`. |
| `arr.flatMap(f)` | `xs.flat_map(f)` | Hàm đối số trả về danh sách; kết quả được nối phẳng một mức. |
| `arr.filter(x => x != null)` (kiểu thủ công) | `xs.filter_map(f)` | Hàm đối số trả về `Option`; `None` bị loại, `Some(v)` giữ `v`. |
| `arr.push(...)` | `xs.push(v)` trên `var` | `push` cập nhật giá trị danh sách biến đổi được tại chỗ theo kiểu thao tác của ViScript. |
| `arr.sort()` (tại chỗ) | `list.sort(xs)` hoặc `xs.sort()` | `sort` trả danh sách mới; cần gán lại kể cả với biến `var`. |
| `arr.join("-")` | `xs.join("-")` | Nối chuỗi từ danh sách. |
| `arr.includes(x)` / `arr.indexOf(x)` | `xs.contains(x)` / `xs.index_of(x)` | `index_of` trả `Option[int]`, không trả `-1`. |
| `Object.keys(o)` | `m.keys()` | Bản đồ giữ thứ tự chèn; `keys()` phản ánh thứ tự đó. |
| `JSON.parse` / `JSON.stringify` | `json.decode` / `json.encode` | Các hàm trả `Result`; cần xử lý bằng `match` hoặc `?`. |
| `try/catch` | `Result[T, E]` + `match` / `?` | Lỗi nghiệp vụ được mô hình hóa bằng `Result`; `panic` là trap. |
| `Promise` / `async` / `await` | `async fn` trả `Task[T]`; `await` / `spawn` | Gọi hàm async tạo tác vụ; thân hàm chỉ chạy khi `await` hoặc `spawn`. |
| `setTimeout` | `time.sleep_ms(n)` | `sleep_ms` chặn luồng hiện tại ngoài frame async; trong frame async được bật, nó nhường lịch hợp tác theo timer. |
| `obj?.field` / `x ?? y` | `opt?.field` / `opt ?? y` | Chỉ áp dụng cho `Option`, không áp dụng cho `Result`. |

## Ví dụ đối chiếu

### 1. Biến, nội suy chuỗi và hàm mũi tên

JavaScript/TypeScript thường cho phép gán lại biến `let` và dùng template string:

```js
let ten = "An";
let tuoi = 20;
tuoi += 1;
console.log(`Xin chào, ${ten}! tuoi=${tuoi}`);
const nhanDoi = (x) => x * 2;
console.log([1, 2, 3].map(x => x * 2));
```

ViScript phân biệt rõ biến bất biến (`let`) và biến có thể gán lại (`var`), đồng thời dùng nội suy chuỗi bằng `{...}`:

```python
fn main():
    let ten = "An"
    var tuoi = 20
    tuoi += 1
    print("Xin chào, {ten}! tuoi={tuoi}")
    print(1 == 1, 1 != 2)
    let nhan_doi = (x: int) => x * 2
    print(nhan_doi(21))
    print([1, 2, 3].map(x => x * 2))
```

### 2. Biến đổi danh sách và vòng lặp

JavaScript/TypeScript:

```js
const xs = [1, 2, 3, 4];
console.log(xs.filter(x => x > 2).map(x => x * x));
console.log(xs.reduce((a, x) => a + x, 0));
const ys = xs.slice();
ys.push(5);
const zs = [3, 1, 2];
zs.sort(); // sắp xếp tại chỗ
```

ViScript dùng phương thức cho `map`/`filter`, hàm `list.reduce` cho phép gộp, và `sort` trả danh sách mới:

```python
use std/list

fn main():
    let xs = [1, 2, 3, 4]
    print(xs.filter(x => x > 2).map(x => x * x))
    print(list.reduce(xs, 0, (a, x) => a + x))
    var ys = xs
    ys = ys.push(5)
    print(ys)
    print(list.sort([3, 1, 2]))
    print(["a", "b", "c"].join("-"))
    print(xs.contains(2), xs.contains(9))
    print(xs.index_of(3), xs.index_of(9))
```

### 3. Ánh xạ, bản ghi và JSON

Đối tượng JavaScript có thể trộn nhiều kiểu giá trị. Trong ViScript, ánh xạ (map) đồng kiểu phù hợp cho dữ liệu khóa-giá trị đồng nhất; dữ liệu có cấu trúc hỗn hợp kiểu nên dùng `type` (bản ghi) hoặc `Json`.

```python
use std/json

fn main():
    let m = {"b": 2, "a": 1}
    print(m.keys())
    print(m.get("a"), m.get("z"), m.get_or("z", 99))
    match json.encode(m):
        Ok(s): print(s)
        Err(e): print(e.message)
    let v = match json.decode(r"""{"b":2}"""):
        Ok(x): x
        Err(e): panic(e.message)
    match json.get_path(v, "b"):
        Some(x): print(json.as_int(x) ?? 0)
        None: print(0)
```

Nhận xét: `m.get(k)` trả `Option`; khóa vắng mặt không phải là lỗi ngoại lệ mà là `None`. Ngược lại, truy cập dạng `m[k]` với khóa thiếu sẽ gây trap.

### 4. Kiểu dữ liệu, so khớp mẫu và phương thức

JavaScript/TypeScript:

```js
class Nguoi {
  constructor(ten, tuoi) { this.ten = ten; this.tuoi = tuoi; }
  chao() { return `Chào ${this.ten} ${this.tuoi}`; }
}
const a = new Nguoi("An", 30);
const b = { ...a, tuoi: 31 };
```

ViScript dùng `type` để khai báo bản ghi và `impl` để gắn phương thức. Biểu thức `with` tạo bản sao có trường được cập nhật:

```python
type Nguoi:
    ten: str
    tuoi: int

impl Nguoi:
    fn chao(self) -> str:
        "Chào {self.ten} {self.tuoi}"

fn main():
    let a = Nguoi(ten: "An", tuoi: 30)
    print(a.chao())
    let b: Nguoi = a with tuoi: 31
    print(b.tuoi, a.tuoi)
    match 1:
        1: print("một")
        _: print("khác")
    match 9:
        1: print("một")
        _: print("khác")
    for i in 0..3:
        print(i)
    for x in [10, 20]:
        print(x)
```

### 5. Bất đồng bộ với `Task`

`async fn` trong ViScript trả về `Task[T]`. Lời gọi hàm async chỉ tạo tác vụ; thân hàm chỉ chạy khi tác vụ được `await` hoặc được lập lịch bằng `spawn`.

```python
async fn tang(x: int) -> int:
    x + 1

fn main():
    let t = tang(41)
    print("chưa chạy")
    let v = await t
    print(v)
    let a = spawn tang(19)
    let b = spawn tang(39)
    print(await a, await b)
```

Điểm khác biệt cốt yếu so với `Promise` của JavaScript: việc tạo `Task` không đồng nghĩa với việc thực thi thân hàm.

### 6. Lỗi và giá trị tùy chọn

ViScript không dùng `try/catch` cho luồng lỗi thông thường. Hàm có thể trả `Result[T, E]`, và người gọi xử lý bằng `match`, toán tử `?`, hoặc các phép kết hợp phù hợp. Toán tử `?.` và `??` chỉ dùng cho `Option`.

```python
fn nua(x: int) -> Result[int, str]:
    if x < 0:
        Err("âm")
    else:
        Ok(x // 2)

type Nguoi:
    ten: str

fn tim(x: int) -> Nguoi?:
    if x == 1:
        Some(Nguoi(ten: "An"))
    else:
        None

fn main():
    match nua(-1):
        Ok(n): print(n)
        Err(e): print("lỗi: " + e)
    print(tim(1)?.ten ?? "không có")
    print(tim(9)?.ten ?? "không có")
    let xs = [1, 2]
    print(xs.get(9) ?? -1)
```

## Sai khác quan trọng

1. **Không có truthiness.** Điều kiện trong `if`, `while` và biểu thức logic phải có kiểu `bool`. Các cách viết như `if xs:` hoặc `if 1:` không hợp lệ.
2. **`==` thay cho `===`.** ViScript không có `===`/`!==`. Toán tử `==`/`!=` là phép so sánh bằng của ngôn ngữ.
3. **`None` và `Option` thay cho `null`/`undefined`.** Giá trị có thể vắng mặt được biểu diễn bằng `T?` (`Option[T]`). Cần phân biệt `None` với lỗi (`Result`).
4. **`sort` không sửa tại chỗ.** `list.sort(xs)` và `xs.sort()` trả danh sách mới. Nếu muốn cập nhật biến, phải gán lại (ví dụ `xs = xs.sort()`).
5. **Bản đồ đồng kiểu và thứ tự chèn.** Map literal như `{"b": 2, "a": 1}` phù hợp cho giá trị đồng kiểu và giữ thứ tự chèn. Dữ liệu hỗn hợp kiểu nên dùng `type` (bản ghi) hoặc `Json`.
6. **Truy cập khóa thiếu có ngữ nghĩa khác nhau.** `m.get(k)` trả `Option` và cho phép xử lý an toàn; `m[k]` với khóa thiếu gây trap.
7. **JSON là API trả `Result`.** `json.decode` và `json.encode` trả `Result`, do đó người gọi phải xử lý nhánh lỗi. Việc bóc giá trị JSON thường kết hợp `json.get_path` với các hàm như `json.as_int`/`json.as_str`.
8. **`Result` không dùng `?.`/`??`.** Các toán tử `?.` và `??` chỉ dành cho `Option`. Áp dụng lên `Result` hoặc kiểu không phải `Option` sẽ bị từ chối bởi trình kiểm tra kiểu.
9. **Mô hình bất đồng bộ là `Task`, không phải `Promise`.** Lời gọi `async fn` không chạy thân hàm. Cần `await` để lấy kết quả hoặc `spawn` để đưa tác vụ vào lịch thực thi.
10. **Không có `try/catch`, `setTimeout`, `typeof`.** Luồng lỗi dùng `Result`/`panic`; chờ thời gian dùng `time.sleep_ms`; kiểm tra và phân nhánh theo kiểu/giá trị dựa vào hệ kiểu và `match`.

## Lộ trình chuyển đổi

1. **Chuẩn hóa mô hình biến.** Thay `const`/`let` của JavaScript bằng `let` (bất biến) hoặc `var` (gán lại). Với hằng cấp tệp, khai báo `const` có kiểu rõ ràng.
2. **Loại bỏ truthiness và so sánh lỏng.** Viết lại mọi điều kiện về biểu thức `bool`; thay `===`/`!==` bằng `==`/`!=`; thay kiểm tra `null`/`undefined` bằng `Option` (`None`, `Some`, `??`, `match`).
3. **Chuyển cấu trúc dữ liệu.** Dùng danh sách cho mảng; dùng map đồng kiểu cho đối tượng đồng nhất; dùng `type`/`record` cho dữ liệu có trường cố định và khác kiểu. Thay các API như `includes/indexOf/Object.keys` bằng `contains/index_of/keys`.
4. **Chuyển xử lý lỗi.** Thay `throw/try/catch` bằng giá trị `Result` và luồng xử lý tường minh (`match`, `?`). Chỉ dùng `panic` cho tình huống không thể phục hồi hoặc lỗi lập trình.
5. **Chuyển mô hình bất đồng bộ.** Thay `Promise` bằng `Task[T]`; đảm bảo mọi lời gọi `async fn` được `await` hoặc `spawn`. Rà lại các điểm từng dùng `setTimeout` để quyết định dùng `time.sleep_ms` hoặc thiết kế lại luồng.
6. **Rà soát bằng công cụ của ViScript.** Chạy kiểm tra cú pháp/kiểu và định dạng mã trước khi thực thi:

```bash
vis check <tệp.vis>
vis fmt --check <tệp.vis>
vis run <tệp.vis>
```

## Tham chiếu

- [Xử lý hàm](xu-ly-ham.md)
- [Xử lý danh sách](xu-ly-danh-sach.md)
- [Xử lý Map và Set](xu-ly-map-va-set.md)
- [Xử lý lỗi](xu-ly-loi.md)
- [Xử lý bất đồng bộ](xu-ly-bat-dong-bo.md)
- [Xử lý kiểu và match](xu-ly-kieu-va-match.md)
- [Bảng tra cứu nhanh (cheat sheet)](xu-ly-cheat-sheet.md)

Ghi chú: các lệnh `vis check`, `vis fmt --check`, và `vis run` nêu trong tài liệu phản ánh giao diện dòng lệnh của ViScript hiện hành; chi tiết tham số có thể xem bằng `vis --help`.
