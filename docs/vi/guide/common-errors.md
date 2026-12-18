<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Lỗi thường gặp & mã thoát

Khi chương trình chưa chạy được, hãy nhìn khung **stderr / chẩn đoán** trước: lỗi có dạng `Dòng X, cột Y: error VSxxxx: thông điệp` (bản thô có thể hiện đầu dòng kiểu `-:2:5: error VS…:`). Mã `VSxxxx` cho biết loại lỗi; ở máy thật còn tra được bằng `vis explain VSxxxx`.

Một lưu ý quan trọng: parser **thu hồi theo câu lệnh** và báo các lỗi độc lập cùng lúc. Sửa từng lỗi được báo rồi chạy lại, đừng sửa lan man cả tệp cùng lúc.

## Mã thoát

| Mã | Ý nghĩa | Thường do |
|---|---|---|
| `0` | Chạy sạch | Không có |
| `1` | `main` trả `Err`, hoặc lệnh kiểm tra (`check`/`fmt --check`/`test`) thất bại | Chương trình tự báo lỗi dự kiến bằng `Result` |
| `2` | Lỗi cú pháp/kiểu trước khi chạy; dùng sai lệnh; vi phạm quyền (`VS0604`) | Thường gặp nhất khi mới học |
| `101` | Trap lúc chạy (`VS05xx`) | `assert` sai, chia cho 0, chỉ số ngoài phạm vi, tràn `i64`, `panic(...)`, vượt ngân sách |

Lưu ý dễ lầm: `fn main() -> int` trả về `3` vẫn thoát **0**, giá trị `int` trả về không phải mã thoát. Chỉ `Result::Err` từ `main` mới cho mã **1**.

## Các lỗi sửa nhanh

### 1. Gán lại biến `let` - `VS0413`

`let` không đổi được giá trị. Muốn thay đổi thì khai `var`:

```
var x = 1
x = 2
```

<!-- vis:embed title="Thử lỗi VS0413 tại chỗ" -->
```vis
let x = 1
x = 2        # VS0413: let bất biến
```

### 2. Khai trùng tên `var` - `VS0302`

<!-- vis:embed title="Thử lỗi VS0302 tại chỗ" -->
```vis
var x = 1
var x = 2    # VS0302: khai báo trùng trong cùng phạm vi
```

Khác với `let` (được che tên trong cùng phạm vi), `var` không khai lại được. Gán lại giá trị thay vì khai lại, hoặc đổi tên biến.

### 3. `const` thiếu kiểu - `VS0204`

<!-- vis:embed title="Thử lỗi VS0204 tại chỗ" -->
```vis
const N = 10            # VS0204: const bắt buộc ghi kiểu
const N: int = 10       # đúng
```

### 4. Cộng chuỗi với số - lỗi kiểu `VS0412`/`VS0414`

<!-- vis:embed title="Thử lỗi cộng chuỗi với số" -->
```vis
print("a" + 1)          # lỗi kiểu: str và int không cộng được
```

Chỉ `str + str` mới nối chuỗi. Muốn in cả chữ lẫn số, dùng nội suy hoặc nhiều đối số:

<!-- vis:embed title="Thử cách in đúng" -->
```vis
print("a {1}")          # nội suy
print("a", 1)           # hai đối số, cách nhau 1 dấu cách
```

Cùng họ lỗi này: cộng khác đơn vị đo khác loại (ví dụ `1kb + 1h`) cũng là lỗi kiểu, chỉ cộng được các đơn vị cùng loại như `1kb + 1kib` hay `2h + 30m`.

### 5. `match` thiếu nhánh - `VS0402`

<!-- vis:embed title="Thử lỗi thiếu nhánh match" -->
```vis
enum Shape:
    Circle(float), Empty

let s = Circle(2.0)
match s:
    Circle(r): "tròn {r}"    # VS0402: thiếu nhánh Empty
```

`match` phải xét hết mọi trường hợp. Nhánh có điều kiện kèm theo (`Circle(r) if r > 100`) **không** được tính là đã xét, vẫn phải có nhánh phủ phần còn lại, thêm `_` nếu cần:

```
_ : "khác"
```

### 6. Viết thường `some`/`none` - `VS0301`; `alias`/`newtype` đã bỏ - `VS0203`

<!-- vis:embed title="Thử lỗi some viết thường" -->
```vis
let x = some(5)     # sai: Some/None/Ok/Err viết hoa
let x = Some(5)     # đúng, cả khi dựng giá trị lẫn khi match
```

Viết thường `some(5)` báo không tồn tại (`VS0301`): dùng `Some`/`None`/`Ok`/`Err` viết hoa. `alias` và `newtype` là từ khoá đã bỏ (`VS0203`): dùng `type Id = int` thay `alias`, và `type Email(str)` thay `newtype`.

### 7. Chỉ số ngoài phạm vi - `VS0503`, thoát 101

<!-- vis:embed title="Thử lỗi chỉ số ngoài phạm vi" -->
```vis
let items = [1, 2, 3]
print(items[9])        # trap VS0503 vì 9 ngoài phạm vi
```

Lấy chỉ số an toàn (trả `T?`, không trap) rồi đặt giá trị mặc định:

<!-- vis:embed title="Thử lấy chỉ số an toàn" -->
```vis
let items = [1, 2, 3]
print(items[9]? ?? -1)     # -1
print(items.get(9))        # None
```

### 8. Chia cho 0 và `assert` sai - thoát 101

Chia nguyên/lấy dư cho 0 là trap `VS0502`; `assert false` và `panic("…")` là trap `VS0501`. Cả hai đều thoát **101**, chương trình dừng ngay tại dòng đó, stdout đã in trước đó vẫn còn ở khung stdout. Kiểm tra điều kiện trước khi chia thay vì để trap.

### 9. Cú pháp "quen tay" nhưng ViScript khác

```
1 < x < 10     # không có so sánh chuỗi: viết 1 < x and x < 10
1.             # không có float này: viết 1.0
s[1]           # không đánh chỉ số trực tiếp vào chuỗi:
               # dùng s.chars(), s.char_at(i), s.byte_len(), s.char_count()
```

Ngoài ra: `/` luôn cho `float` (`7 / 2` là `3.5`); muốn chia nguyên dùng `//` (`7 // 2` là `3`). Muốn tăng biến dùng `x += 1` (không có `++`/`--`).

### 10. Bản ghi `{…}` trộn loại khoá - `VS0207`, và phải đủ trường

Trong `{…}`, hoặc mọi khoá là định danh trần (bản ghi), hoặc mọi khoá là chuỗi/biểu thức trong ngoặc (map). Trộn hai loại cho lỗi `VS0207`. Bản ghi theo kiểu `type` còn phải liệt kê đủ trường trong literal `{name: …}`; giá trị mặc định của trường chỉ tự áp khi dựng bằng tên kiểu: `User(name: "An")`.

### 11. Thụt lề và tab - `VS0107` / `VS0109`

Đơn vị thụt lề do cấp đầu tiên trong tệp quyết định; trộn 2 và 4 dấu cách là lỗi. Tab bị báo `VS0107` (vẫn đọc tiếp để sửa tự động ở máy thật bằng `vis fmt`), trên web, hãy thay tab bằng dấu cách.

### 12. Dấu `%` không phải phần trăm - `VS0202`

`%` là phép lấy dư. Phần trăm viết liền đơn vị: `50pct` (cộng được với `10pct`; `50pct + 1kb` là lỗi kiểu).

### 13. Khối else của `let … else` không thoát - `VS0206`

Đoạn rút gọn sau cần đặt trong hàm có `f` trả `Result[T, E]` và biến `e` trong phạm vi; thiếu ngữ cảnh sẽ báo tên chưa khai báo che mất `VS0206`:

```
fn get() -> int:
    let v = f() else:
        print(e)        # VS0206: rơi xuống cuối khối else
    return v
```

Khối `else` khi gặp `Err`/`None` phải thoát mọi nhánh (`return`, `break`, `continue`, hoặc `panic(...)`), in ra rồi rơi tiếp xuống dưới là sai.

## Riêng bản web: tính năng bị từ chối và trần lượt chạy

- **`std/fs` / `std/net` / `std/proc` / `std/sqlite` trên web** → thường là `VS0604`, thoát **2**. Bản web không cấp thư mục, mạng, tiến trình ngoài hay SQLite: dữ liệu phải nằm trong bộ nhớ như các bài trong lộ trình học. Ở máy thật, lỗi quyền cũng cho `VS0604` + thoát 2 nhưng nguyên nhân khác (chưa khai `cap[...]`), trên web không có cờ `--no-strict-caps` để tắt, vì giới hạn nằm ở tầng host của trình duyệt.

- **Vòng lặp vô hạn** → chương trình dừng bằng ngân sách thực thi ngữ nghĩa (`VS0510`, thoát 101); nếu ngân sách chưa kịp chặn thì trần thời gian của trang (mặc định 10 giây) dừng lượt chạy và tạo lại Worker. Sửa điều kiện dừng của vòng lặp rồi chạy lại.

- **Đầu ra rất dài** → mỗi luồng chỉ giữ tối đa 256 KiB đầu; gặp vòng in vô hạn, trang đánh dấu "bị cắt" thay vì treo.

---
