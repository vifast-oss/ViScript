# 03 — `Result`, `Ok`, `Err` và ô ảo của hàm khởi tạo

## Mục tiêu học tập

Sau khi hoàn thành bài học này, người học có thể:

- Trình bày được cấu trúc khái niệm của kiểu `Result[T, E]` cùng hai hàm khởi tạo `Ok` và `Err`.
- Giải thích được khái niệm "ô ảo" (*phantom slot*) khi một hàm khởi tạo chỉ cung cấp giá trị cho một nhánh của `Result`.
- Phân biệt được trường hợp ô ảo được ngữ cảnh đích bổ sung kiểu hợp lệ với trường hợp mâu thuẫn kiểu thực sự bị chặn.
- Mô tả được vai trò của cổng kiểu-cuối (*final type gate*) và điều kiện phát sinh chẩn đoán `VS0412`.

## Điều kiện tiên quyết

- Đã nắm các khái niệm cơ bản ở Bài 01 (kiểu dữ liệu, giá trị, thông báo lỗi kiểu) và Bài 02 (tham số kiểu/generic ở mức nhập môn).
- Đã biết cú pháp khai báo hàm, ràng buộc kiểu bằng chú thích `let x: T = ...`, và cách đọc chữ ký hàm `fn f() -> T`.
- Có thể chạy các ví dụ ViScript bằng công cụ `vis` trong môi trường dự án.

## Nội dung cốt lõi

### 1. `Result[T, E]` như một lựa chọn có hai nhánh

Kiểu `Result[T, E]` biểu diễn một kết quả có đúng hai khả năng loại trừ nhau:

- `Ok(v)`: nhánh thành công, mang giá trị `v` thuộc kiểu `T`.
- `Err(e)`: nhánh thất bại, mang giá trị `e` thuộc kiểu `E`.

Tại mỗi thời điểm, chỉ một nhánh mang giá trị thực. Nhánh còn lại không có giá trị thực, nhưng vẫn tồn tại ở mức cấu trúc kiểu. Cách hình dung này tương tự một biểu mẫu chỉ cho phép tích một trong hai ô: ô được chọn có nội dung, ô không được chọn để trống.

Trong ViScript, `Ok` và `Err` là hai hàm khởi tạo (*constructor*) của `Result`. Mỗi hàm khởi tạo chỉ điền dữ liệu cho một nhánh:

```text
Biểu mẫu lựa chọn                  Result[int, str]
---------------------------        -----------------------------
[X] Thành công (có dữ liệu)        [X] Ok(1)      <- mang giá trị 1
[ ] Thất bại                       [ ] Err        <- không có giá trị thực
```

Ví dụ, `Result[int, str]` được đọc là: "kết quả mà khi thành công mang số nguyên `int`, khi thất bại mang chuỗi `str` báo lỗi".

### 2. Ô ảo (*phantom slot*)

Khi viết `Err("e")`, biểu thức này chỉ cung cấp thông tin cho nhánh `Err`: giá trị `"e"` có kiểu `str`. Nhánh `Ok` không được cung cấp giá trị, do đó kiểu của nhánh `Ok` chưa được xác định chỉ từ riêng biểu thức đó.

Nhánh chưa có giá trị thực nhưng vẫn là một thành phần của kiểu `Result` được gọi là **ô ảo** (*phantom slot*). Thuật ngữ này chỉ trạng thái "có vị trí trong cấu trúc kiểu, nhưng chưa có giá trị thực tại vị trí đó".

Do đó, xét riêng `Err("e")`, hệ thống kiểu biết:

- nhánh `Err` mang `str`;
- nhánh `Ok` còn bỏ trống về mặt thông tin kiểu.

Ô trống này chưa phải là lỗi nếu ngữ cảnh sử dụng cung cấp đủ thông tin để xác định kiểu còn thiếu.

### 3. Bổ sung kiểu cho ô ảo từ ngữ cảnh đích

Khi một biểu thức có ô ảo được đặt vào vị trí có kiểu đích tường minh (*explicit type*), trình kiểm tra kiểu có thể dùng kiểu đích để bổ sung kiểu cho ô ảo. Đây là cơ chế hợp nhất ô ảo theo hàm khởi tạo.

Xét ví dụ:

```vis
fn main():
    let r: Result[int, str] = Err("e")   # đích ghi rõ: Ok là int, Err là str
    print(r)                              # in: Err(e)
    let xs: list[Result[int, str]] = [r] # đưa r vào danh sách có cùng kiểu đích
    print(xs)                             # in: [Err(e)]
```

Phân tích:

1. `Err("e")` tự thân xác định nhánh `Err` là `str`, còn nhánh `Ok` là ô ảo.
2. Kiểu đích của `r` là `Result[int, str]`, nên ô ảo `Ok` được xác định là `int`.
3. Không có mâu thuẫn giữa thông tin từ biểu thức (`Err` là `str`) và thông tin từ kiểu đích (`Err` phải là `str`, `Ok` phải là `int`).
4. Vì vậy, phép gán là hợp lệ.

Sơ đồ minh họa:

```text
Riêng Err("e")                    Kiểu đích Result[int, str]
+---------------------+           +-----------------------------+
| Nhánh Err: "e" (có) |           | Nhánh Err: str  <- khớp     |
| Nhánh Ok:  ??? (ảo) |  bổ sung  | Nhánh Ok:  int  <- đích điền|
+---------------------+  -------> +-----------------------------+
```

Nguyên tắc cần nhớ: ô ảo chỉ được chấp nhận khi kiểu đích xác định được nó và không phát sinh mâu thuẫn.

### 4. Khi ô ảo trở thành lỗi kiểu thực sự

Ô ảo không đồng nghĩa với "luôn được chấp nhận". Có hai tình huống cần phân biệt.

**Tình huống A — ô ảo được giải quyết:** kiểu đích cung cấp đủ thông tin, không có mâu thuẫn. Ví dụ `Err("e")` gán vào `Result[int, str]` là hợp lệ.

**Tình huống B — mâu thuẫn kiểu thực sự:** giá trị thực có kiểu không tương thích với kiểu đích. Khi đó không thể "tha" cho biểu thức chỉ vì có phần còn thiếu ở nơi khác.

```vis
fn main():
    let h = fn(x): Ok(x)                    # hàm chưa có chú thích kiểu đầy đủ
    let v: list[Result[int, str]] = [h("s")] # h("s") cho Ok mang str, nhưng đích cần int
    print(v)                                 # bị chặn bởi VS0412, không in ra
```

Phân tích:

- `h("s")` tạo ra `Ok` mang giá trị chuỗi `"s"`.
- Kiểu đích yêu cầu phần tử có dạng `Result[int, str]`, tức nhánh `Ok` phải mang `int`.
- Chuỗi `"s"` không tương thích với `int`; đây là mâu thuẫn thực, không phải merely thiếu thông tin.
- Trình kiểm tra kiểu chặn tại cổng kiểu-cuối với mã `VS0412`.

So sánh:

```text
Tình huống                             Kết luận
-------------------------------------  --------------------------------------
Ô trống nhưng kiểu đích xác định được  Err("e") + Result[int, str] -> hợp lệ
Giá trị thực sai kiểu với đích         h("s") + đích cần Ok(int)    -> chặn VS0412
```

### 5. Cổng kiểu-cuối (*final type gate*)

**Cổng kiểu-cuối** (*final type gate*) là bước kiểm tra cuối trước khi một giá trị được gắn vào một vị trí có kiểu đích đã được ghi rõ (ví dụ một ràng buộc `let xs: list[...] = ...`).

Về mặt khái niệm, cổng này xem xét ba câu hỏi:

1. Kiểu nguồn còn chứa `{error}` lồng bên trong hay không?
2. `{error}` đó có bắt nguồn từ generic hay không? (chủ đề liên quan ở Bài 02).
3. `{error}` đó có sinh ra từ danh sách rỗng hay không?

Danh sách rỗng `[]` cũng có một dạng ô ảo: chưa xác định được kiểu phần tử. Do đó, `[]` gán vào `list[int]` là hợp lệ vì kiểu đích xác định phần tử là `int`.

Cổng kiểu-cuối phát sinh `VS0412` khi đồng thời thỏa các điều kiện sau:

- vẫn còn `{error}` lồng trong kiểu nguồn;
- `{error}` đó không bắt nguồn từ generic;
- `{error}` đó không sinh ra từ danh sách rỗng;
- kiểu đích cũng không tự mang `{error}` để dung hòa.

Khi bị chặn, thông điệp gợi ý bổ sung chú thích kiểu tường minh tại điểm khai báo. Nói cách khác, cổng kiểu-cuối chỉ chấp nhận ô ảo khi có cơ sở kiểu rõ ràng để điền vào; nếu còn thiếu thông tin không thể suy ra an toàn, phép gán bị từ chối.

## Ví dụ minh hoạ

### Ví dụ 1: Quan sát nhánh `Ok` và `Err` bằng `match`

```vis
fn f() -> Result[int, str]:   # hàm f trả về Result: Ok mang int, Err mang str
    Ok(1)                     # khởi tạo nhánh Ok, mang số 1

match f():                    # phân nhánh theo dạng giá trị trả về
    Ok(v): print(v)           # nếu là Ok thì lấy giá trị trong v và in ra
    Err(e): print(e)          # nếu là Err thì lấy thông báo lỗi trong e và in ra
```

Kết quả: chương trình in `1`.

Biến thể thất bại:

```vis
fn f() -> Result[int, str]:   # cùng kiểu trả về như trên
    Err("hỏng")               # khởi tạo nhánh Err, mang chuỗi "hỏng"
match f():                    # phân nhánh theo dạng giá trị
    Ok(v): print(v)           # nhánh này không được chọn trong trường hợp này
    Err(e): print(e)          # nhánh này được chọn, in: hỏng
```

Kết quả: chương trình in `hỏng`.

Trong hai ví dụ trên, `match` là cấu trúc phân nhánh theo mẫu (*pattern matching*): mẫu `Ok(v)` khớp khi giá trị là nhánh `Ok` và gán phần bên trong cho `v`; mẫu `Err(e)` khớp khi giá trị là nhánh `Err`.

### Ví dụ 2: Ô ảo được kiểu đích bổ sung

```vis
fn main():
    let r: Result[int, str] = Err("e")   # kiểu đích xác định Ok là int, Err là str
    print(r)                              # in: Err(e)
    let xs: list[Result[int, str]] = [r] # danh sách có cùng kiểu đích
    print(xs)                             # in: [Err(e)]
```

Kết quả: cả hai lệnh `print` đều cho đầu ra hợp lệ. Ô ảo `Ok` của `Err("e")` được xác định là `int` nhờ kiểu đích.

### Ví dụ 3: Hai nhánh `if` hợp nhất về cùng một kiểu đích

```vis
fn f(b: bool) -> list[Result[int, str]]:  # trả về danh sách Result[int, str]
    if b:                                  # nếu b đúng:
        [Err("x")]                         #   tạo Err, ô Ok còn ảo
    else:                                  # nếu b sai:
        [Ok(1)]                            #   tạo Ok, ô Err còn ảo
fn main():
    print(f(true))                         # in: [Err(x)]
    print(f(false))                        # in: [Ok(1)]
```

Mỗi nhánh chỉ xác định trực tiếp một phía của `Result`, nhưng chữ ký hàm đã cung cấp kiểu đích chung `Result[int, str]`. Do đó, hai nhánh đều có thể được hợp nhất thành cùng một kiểu.

### Ví dụ 4: Mâu thuẫn kiểu thực sự bị cổng kiểu-cuối chặn

```vis
fn main():
    let h = fn(x): Ok(x)                          # chưa có chú thích kiểu đầy đủ
    let v: list[Result[int, str]] = [Ok(1), h("s")] # một phần tử phù hợp, một phần tử mâu thuẫn
    print(v)                                       # bị chặn VS0412
```

`Ok(1)` phù hợp với kiểu đích. Tuy nhiên `h("s")` tạo ra `Ok` mang chuỗi trong khi đích yêu cầu `Ok` mang `int`. Cổng kiểu-cuối kiểm tra từng phần tử; chỉ cần một phần tử mâu thuẫn thực sự, toàn bộ giá trị không được chấp nhận.

```text
[ Ok(1) , h("s") ]
    phù hợp  mâu thuẫn thực (str ở vị trí cần int)
        \      /
         \    /
          -> bị chặn bởi VS0412
```

## Bài tập/kiểm chứng

### Bài tập

1. Biểu thức `let r: Result[int, str] = Err("e")` có hợp lệ không? Ô ảo nào được bổ sung, và được bổ sung thành kiểu gì?
2. Vì sao `let v: list[Result[int, str]] = [Ok(1), h("s")]` vẫn bị `VS0412` dù `Ok(1)` phù hợp kiểu đích?
3. Danh sách rỗng `[]` khi gán vào `list[int]` có chứa ô ảo hay không? Kiểu đích bổ sung thông tin gì?

### Gợi ý kiểm chứng

- Chạy lại các ví dụ ở mục "Ví dụ minh hoạ" bằng lệnh `vis` với từng tệp `.vis` tương ứng.
- Quan sát trường hợp hợp lệ: chương trình in ra kết quả như chú thích.
- Quan sát trường hợp mâu thuẫn: trình kiểm tra kiểu báo `VS0412` thay vì cho chương trình chạy với dữ liệu sai kiểu.

### Đáp án gợi ý

1. Hợp lệ. Ô ảo là nhánh `Ok` của `Err("e")`; kiểu đích `Result[int, str]` xác định ô ảo này là `int`, trong khi nhánh `Err` mang `"e"` khớp với `str`.
2. Vì cổng kiểu-cuối kiểm tra từng phần tử. `h("s")` tạo ra nhánh `Ok` mang chuỗi, mâu thuẫn trực tiếp với vị trí cần `int`; đây là lỗi kiểu thực sự, không được phần tử hợp lệ khác "bù trừ".
3. Có. Danh sách rỗng chưa có thông tin về kiểu phần tử. Kiểu đích `list[int]` bổ sung thông tin đó, nên phần tử được xác định là `int` và biểu thức là hợp lệ.

## Tham chiếu

- Tài liệu học tập liên quan trong cùng bộ: `docs/hoc-tap/01-kieu-tinh-va-loi-error.md`, `docs/hoc-tap/02-generic-va-bien-T.md`.
- Ví dụ ngữ nghĩa `Result`: `test/sem/result/ok.vis`, `test/sem/result/err.vis`.
- Ca kiểm thử hợp nhất ô ảo và chặn `VS0412`: `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs` (các hàm `ret_if_list_err_ok`, `ret_mixed_branches_ok`, `ret_undet_elements_rejected`).
- Cài đặt cổng kiểu-cuối: `crates/vis-types/src/tyck/hop/coerce.rs` (hàm `kiem_kieu_cuoi`).
- Thuật ngữ dùng trong bài: *phantom slot* (ô ảo), *constructor* (hàm khởi tạo), *explicit type* (kiểu tường minh), *final type gate* (cổng kiểu-cuối), *pattern matching* (phân nhánh theo mẫu).
