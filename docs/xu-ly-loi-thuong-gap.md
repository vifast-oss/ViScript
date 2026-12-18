<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý lỗi thường gặp trong ViScript

Tài liệu này tổng hợp các lỗi thường gặp khi biên dịch và chạy chương trình ViScript, đồng thời đề xuất cách nhận diện và khắc phục theo từng nhóm. Nội dung được viết cho ViScript `v0.11.0` và bám theo thông điệp chẩn đoán, mã lỗi, lệnh dòng lệnh hiện có.

## Mục tiêu

- Giúp người đọc tra cứu nhanh mã lỗi `VSxxxx` và hiểu ý nghĩa thực dụng của thông điệp.
- Chuẩn hóa cách tiếp cận khi gặp lỗi: quan sát triệu chứng, xác định nguyên nhân khả dĩ, áp dụng cách sửa phù hợp.
- Hạn chế các lỗi lặp lại do khác biệt cú pháp với ngôn ngữ khác hoặc do nhầm quy ước kiểu, thư viện chuẩn và mô hình quyền truy cập của ViScript.

## Phạm vi

- Tài liệu bao quát các chẩn đoán tĩnh thường gặp (cú pháp, tên, kiểu, gọi hàm, trường, nhánh `match`, mô-đun, quyền truy cập) và một số bẫy thời gian chạy (`VS05xx`) cùng hành vi của `main() -> Result`.
- Các ví dụ minh họa sử dụng cú pháp ViScript và lệnh CLI ở mức cơ bản (`vis check`, `vis run`, `vis explain`).
- Tài liệu không thay thế đặc tả ngôn ngữ hay sổ mã đầy đủ; khi cần ngữ nghĩa chi tiết hơn, cần đối chiếu thêm các tài liệu tham chiếu ở cuối trang.
- Tài liệu không bàn sâu về lỗi logic nghiệp vụ; trọng tâm là lỗi có mã chẩn đoán hoặc có triệu chứng kỹ thuật rõ ràng.

## Phân loại lỗi thường gặp

Có thể phân loại các lỗi thường gặp theo năm nhóm chính:

| Nhóm | Mã tiêu biểu | Đặc trưng | Hậu quả quan sát được |
|---|---|---|---|
| Cú pháp theo thói quen ngôn ngữ khác | `VS02xx` | Dùng toán tử/từ khóa/cú pháp của Python, Rust, C/JS... | `vis check` thất bại (exit 1), `vis run` báo lỗi tĩnh (exit 2) |
| Tên hoặc kiểu không tồn tại | `VS03xx` | Viết hoa sai, dùng tên kiểu/khái niệm không thuộc ViScript | Lỗi tĩnh khi kiểm tra hoặc khi chạy |
| Lỗi gọi hàm, truy cập trường, thiếu nhánh | `VS04xx` (một phần) | Sai số đối số, gọi phương thức không có, thiếu nhánh `match` | Lỗi tĩnh |
| Không khớp kiểu và ràng buộc ngữ nghĩa tĩnh | `VS0412`, `VS0413`, `VS0414`, `VS0416` | Kiểu không tương thích, gán sai biến bất biến, phép toán sai kiểu, range sai kiểu | Lỗi tĩnh |
| Lỗi thời gian chạy, quyền truy cập, mô-đun | `VS05xx`, `VS06xx`, `VS07xx` | Trap khi thực thi, thiếu quyền `cap`, không tìm thấy mô-đun | Trap (exit 101) hoặc lỗi tĩnh/quyền/mô-đun tùy trường hợp |

Lưu ý: cùng một mã lỗi có thể tương ứng với nhiều nguyên nhân cụ thể. Đặc biệt, `VS0412` được dùng cho nhiều tình huống không khớp kiểu.

## Triệu chứng, nguyên nhân và cách khắc phục

### 1. Cách đọc chẩn đoán

**Triệu chứng quan sát được**

- Khi kiểm tra tĩnh bằng `vis check file.vis`, đầu ra có dạng TAP với dòng `not ok` và chú thích chứa `# VSxxxx L:C thông_điệp`; tiến trình kết thúc với mã thoát **1**.
- Khi chạy bằng `vis run file.vis`, lỗi tĩnh được in theo dạng `file.vis:L:C: error VSxxxx: …` và kết thúc với mã thoát **2**; trap thời gian chạy kết thúc với mã thoát **101**.
- Có thể tra cứu ý nghĩa mã bằng `vis explain VS0412`. Lệnh này tra **sổ mã chẩn đoán**, không phải chẩn đoán của một chương trình cụ thể.

**Lệnh hỗ trợ**

```sh
vis check file.vis
vis run file.vis
vis explain VS0412
vis explain VS0412 --lang en
vis explain VS0412 --lang ja
vis explain VS0412 --lang zh
vis explain VS0412 --lang ko
vis explain VS0412 --lang all
vis explain --list
vis explain --list --json
vis explain --long VS0412
```

`vis explain --long <mã>` cung cấp thêm phần "Nguyên nhân" và "Cách sửa" theo ngôn ngữ được chọn (`--lang vi|en|ja|zh|ko`).

### 2. VS02xx — sai cú pháp do thói quen từ ngôn ngữ khác

Nhóm này thường phát sinh khi người viết mang cú pháp của Python, Rust, C/JavaScript vào ViScript.

| Viết sai | Thông điệp rút gọn | Nguyên nhân | Cách khắc phục |
|---|---|---|---|
| `if x = 1:` | mong `:`, thật `=` — so sánh dùng `==` | Dùng phép gán thay cho phép so sánh | Đổi thành `==` |
| `a && b` | phép `and` dùng `and` | Dùng toán tử logic kiểu C/JS | Đổi thành `a and b` |
| `if x is None:` | không có toán tử `is` | Dùng cú pháp so sánh đồng nhất kiểu Python | Dùng `==`, `match`, hoặc `??`; kiểm tra thành viên dùng `x in xs` |
| `!x` / `x++` | `mong biểu thức` / `mong xuống dòng` | Dùng toán tử phủ định/tăng kiểu C/JS | Đổi thành `not x` / `x += 1` |
| `let mut x` | mong `=`, thật `mut` | Dùng cú pháp khai báo biến kiểu Rust | Đổi thành `var x` |
| `def` / `class` / `import` | token lạ | Dùng từ khóa của ngôn ngữ khác | Đổi thành `fn` / `type` + `impl` / `use` |

**Ví dụ đúng**

```python
fn main():
    var tong = 0
    for i in 0..3:
        if not (i == 1):
            tong += i
    let ten = "An"
    print("{ten}: {tong}")
```

### 3. VS03xx — tên hoặc kiểu không tồn tại

Nhóm này phản ánh việc sử dụng định danh hoặc tên kiểu không thuộc hệ tên của ViScript.

| Viết sai | Thông điệp rút gọn | Nguyên nhân | Cách khắc phục |
|---|---|---|---|
| `True` / `False` / `None` (viết hoa theo kiểu khác) | `tên không tồn tại` | Sai quy ước chữ hoa/thường của literal | Dùng `true` / `false` / `None` |
| `println` / `null` / `range` | `tên không tồn tại` | Dùng tên hàm/khái niệm không có trong ViScript | Dùng `print(...)`, `None`, `0..n` |
| `String` / `Int` | kiểu không tồn tại | Dùng tên kiểu viết hoa theo ngôn ngữ khác | Dùng `str` / `int` |
| `List` / `Dict` / `Set` | kiểu container chưa hỗ trợ | Dùng tên container không thuộc cú pháp kiểu của ViScript | Dùng `list` / `map` / `set` |
| `void` | kiểu không tồn tại | Dùng kiểu trả về kiểu C/Java | Bỏ `->` hoặc dùng `-> ()` |

### 4. VS04xx — lỗi gọi hàm, trường và nhánh `match`

Nhóm này liên quan đến giao diện gọi hàm/phương thức và tính đầy đủ của phân nhánh.

| Mã | Thông điệp rút gọn | Triệu chứng/nguyên nhân | Cách khắc phục |
|---|---|---|---|
| `VS0401` | `f` cần N đối số | Gọi sai số lượng đối số; dùng tên hàm/phương thức không đúng quy ước | Truyền đúng arity; ví dụ `get(k,d)` → `get_or`; `replace(a,b,n)` → `str.replace_n` |
| `VS0402` | `match` thiếu nhánh | Biểu thức `match` chưa bao phủ trường hợp cần thiết | Bổ sung nhánh như `None:`, `Err(e):`, hoặc `_:` |
| `VS0403` | `list` không có trường `append` | Gọi sai tên phương thức/trường | Đổi `push`; `strip` → `trim`; `m.keys` → `keys()` |
| `VS0405` | bản ghi không có trường `y` | Truy cập trường không tồn tại hoặc dựng bản ghi thiếu trường | Khai báo/đọc đúng tên trường; khi dựng bản ghi thiếu trường cần kiểm tra thông báo `VS0412` tương ứng |

**Ví dụ đúng với `Option` và `match`**

```python
fn tim(x: int) -> int?:
    if x > 0:
        Some(x)
    else:
        None

fn main():
    match tim(3):
        Some(x): print("co {x}")
        None: print("khong")
    match tim(-1):
        Some(x): print(x)
        None: print("khong")
```

### 5. VS0412, VS0413, VS0414, VS0416 — không khớp kiểu và ràng buộc tĩnh

`VS0412` là mã "kiểu không khớp" nhưng được dùng cho nhiều tình huống. Do đó, cần đọc kỹ cặp kiểu hoặc ngữ cảnh ở hai vế của thông điệp.

| Tình huống | Triệu chứng/nguyên nhân | Cách khắc phục |
|---|---|---|
| `int` so với `str` | Giá trị hoặc biểu thức có kiểu không tương thích | Đổi kiểu, dùng `str(i)` hoặc phân tích chuỗi theo ngữ cảnh phù hợp |
| `if xs:` (truthiness) | Dùng container như giá trị luận lý | Đổi thành `if not xs.is_empty():` |
| `??` trên `Result` | Dùng toán tử ghép mặc định của `Option` cho `Result` | Dùng `match` hoặc `else`; chỉ `Option` mới dùng `??` |
| `?.` trên `Result` | Dùng truy cập an toàn kiểu `Option` cho `Result` | Dùng `match`; chỉ `Option` mới dùng `?.` |
| `s[i]` | Cố truy cập chỉ số chuỗi theo kiểu mảng | Dùng `str.char_at(s, i)` hoặc `slice` |
| Dựng record thiếu trường | Thiếu trường bắt buộc khi khởi tạo bản ghi | Truyền đủ các trường bắt buộc |
| `VS0413` | Gán lại giá trị cho biến khai báo bằng `let` | Đổi sang `var` nếu cần gán lại |
| `VS0414` | Phép toán sai kiểu, ví dụ `str + int`, `float % float` | Dùng f-string, đổi phép toán hoặc đổi kiểu |
| `VS0416` | Range không dùng `int` (ví dụ `float`; `size` khi duyệt `for`) | Dùng range `int`; lưu ý `let r = 1mb..2mb` có thể qua kiểm tra nhưng trap `VS0501` khi chạy |
| Thống kê `list[int]` | Gọi `mean`/`median`/`stdev`/`sum_float` với `list[int]` | Chuyển sang `list[float]`, ví dụ `xs.map(x => float(x))` |

**Ví dụ đúng với `map` và `Option`**

```python
fn main():
    let m = {"a": 1, "b": 2}
    print(m.get_or("z", 0), m.keys())
    let xs = [1, 2]
    print(xs.get(9) ?? -1)
```

### 6. VS05xx và hành vi của `main() -> Result`

Nhóm này xuất hiện ở thời gian chạy. Chương trình có thể vượt qua kiểm tra tĩnh nhưng vẫn trap khi thực thi.

| Mã/Tình huống | Triệu chứng | Nguyên nhân | Cách xử lý |
|---|---|---|---|
| `VS0501` | Trap khi chạy | `panic`/`assert` sai, `remove_at` ngoài biên, khoá `sort_by` là `NaN` (trộn kiểu `bool`/`list` đã bị chặn tĩnh) | Kiểm tra điều kiện trước khi gọi; bảo đảm chỉ số hợp lệ và khoá sắp xếp hợp lệ |
| `VS0503` | Trap khi truy cập phần tử | `m["k"]` thiếu khóa; `xs[9]` ngoài biên | Dùng `get`/`get_or`/`xs[i]?` hoặc kiểm tra biên/khóa trước |
| `VS0503`/`VS0501` nói chung | Trap thời gian chạy | Lỗi phát sinh khi thực thi | Không thể bắt bằng `match`; cần phòng ngừa bằng logic chương trình |
| `main() -> Result` trả `Err` | Thoát với mã **1** nhưng `stdout`/`stderr` rỗng | Giá trị lỗi được truyền lên cấp `main` mà không được in ra | Tự `match` và in thông báo lỗi trước khi trả về |

**Ví dụ thao tác danh sách và chuỗi an toàn hơn về mặt cú pháp/kiểu**

```python
use std/list
use std/str

fn main():
    var xs = [3, 1, 2]
    xs.push(4)
    print(list.sort_by(xs, x => x))
    print(str.trim("  ok  "))
```

### 7. VS06xx, VS07xx — quyền truy cập và mô-đun

Nhóm này liên quan đến mô hình quyền (`cap`) và quá trình nạp mô-đun.

| Mã | Ý nghĩa | Triệu chứng/nguyên nhân | Cách khắc phục |
|---|---|---|---|
| `VS0604` | Thiếu quyền `cap[Dir]` / `cap[Net]` / `cap[Proc]` | Chương trình thực hiện thao tác đòi hỏi quyền chưa khai báo; ghi tệp cần quyền ghi | Khai báo đúng `cap` ở `main`; với thao tác ghi cần cấp quyền ghi tương ứng |
| `VS0701` | Không thấy tệp mô-đun | Đường dẫn sai hoặc thiếu tệp `./x.vis`/`./x.vish` | Tạo đúng tệp hoặc chỉnh lại đường dẫn |
| `VS0705` | Không có mô-đun `std.*` | Dùng tên mô-đun chuẩn không đúng | Dùng tên đúng như `std/str`, `std/list`, ... |
| `VS0706` | Chưa cài gói | Phụ thuộc gói chưa được thêm vào dự án | Chạy `vis add foo` |

**Ví dụ khai báo bản ghi và sử dụng trường hợp lệ**

```python
type Diem:
    x: int
    y: int

fn main():
    let p = Diem(x: 1, y: 2)
    print(p.x + p.y)
```

## Quy trình chẩn đoán

Quy trình dưới đây giúp cô lập lỗi một cách có hệ thống và giảm rủi ro sửa sai điểm.

1. **Ghi nhận triệu chứng gốc.** Xác định lỗi xuất hiện ở pha kiểm tra (`vis check`) hay pha chạy (`vis run`), đồng thời ghi lại mã `VSxxxx`, dòng, cột và thông điệp đầy đủ.
2. **Phân loại nhóm lỗi.** Dựa vào mã và thông điệp để xác định nhóm: cú pháp (`VS02xx`), tên/kiểu (`VS03xx`), gọi hàm/trường/nhánh (`VS04xx`), không khớp kiểu/ràng buộc (`VS0412`–`VS0416`), trap thời gian chạy (`VS05xx`), quyền (`VS06xx`) hoặc mô-đun (`VS07xx`).
3. **Tra cứu sổ mã khi cần ngữ cảnh.** Dùng `vis explain VSxxxx` để xem mô tả ngắn; dùng `--long` để xem nguyên nhân và cách sửa; dùng `--lang vi|en|ja|zh|ko|all` khi cần đối chiếu ngôn ngữ.
4. **Tối thiểu hóa mẫu tái lập.** Rút gọn chương trình còn một ca lỗi duy nhất để tránh nhiều nguyên nhân chồng lên nhau.
5. **Áp dụng sửa đổi nhỏ, có mục tiêu.** Ưu tiên sửa đúng theo nguyên nhân đã xác định (đổi toán tử, đổi tên kiểu, bổ sung nhánh `match`, khai báo `cap`, sửa kiểu dữ liệu, v.v.).
6. **Kiểm tra lại bằng lệnh phù hợp.** Chạy `vis check file.vis` để xác nhận lỗi tĩnh đã hết; sau đó chạy `vis run file.vis` để phát hiện trap thời gian chạy còn lại.
7. **Đánh giá lại các bẫy còn tồn tại.** Cần nhớ rằng `check` thành công không bảo đảm chương trình không trap. Các trường hợp như `sort_by` với khóa `NaN`, chỉ số ngoài biên (`xs[i]`), thiếu khóa (`m[k]`), `panic`, hoặc `main() -> Result` trả `Err` vẫn có thể gây lỗi khi chạy.

### Bảng tra nhanh lệnh và tài liệu

| Nhu cầu | Cách thực hiện |
|---|---|
| Xem nghĩa mã lỗi | `vis explain VS0412` |
| Xem giải thích dài | `vis explain --long VS0412` |
| Đối chiếu năm ngôn ngữ | `vis explain VS0412 --lang all` |
| Lấy sổ mã dạng máy đọc được | `vis explain --list --json` |
| Kiểm tra lỗi tĩnh | `vis check file.vis` (exit 1 nếu có lỗi) |
| Chạy chương trình | `vis run file.vis` (exit 2 nếu lỗi tĩnh, exit 101 nếu trap runtime) |
| Xem bảng triệu chứng đầy đủ hơn | [`thu-vien-chuan.md`](thu-vien-chuan.md) §6 |

### Các bẫy cần đặc biệt lưu ý

- **Một mã có thể có nhiều nguyên nhân.** Nhất là `VS0201` và `VS0412`, cần đọc toàn bộ thông điệp.
- **`VS0405` chỉ xuất hiện khi truy cập trường.** Trường hợp dựng bản ghi thiếu trường thường được báo dưới dạng không khớp kiểu (`VS0412`).
- **`check` xanh không đồng nghĩa với chạy an toàn.** Cần kiểm thử thực thi để phát hiện trap như `VS0501`, `VS0503`, `panic`, hoặc `main() -> Result` trả `Err` (thoát 1 im lặng).

## Tham chiếu

- [Quy trình gỡ lỗi chương trình ViScript](go-loi-viscript.md) — quy trình gỡ lỗi tổng quát theo từng bước.
- [Chẩn đoán đa ngữ](chan-doan-da-ngu.md) — cách dùng `vis explain` và các tùy chọn ngôn ngữ.
- [CLI](vi/cli.md) — tham chiếu lệnh `vis check`, `vis run`, `vis explain` và các cờ liên quan.
- [Thư viện chuẩn](thu-vien-chuan.md) — bảng triệu chứng và quy ước API chuẩn (đặc biệt §6).
