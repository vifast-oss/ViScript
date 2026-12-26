# Bài 00 — Lộ trình nhập môn trình kiểm kiểu ViScript

*Tài liệu học tập dành cho người mới tiếp cận ViScript 0.42.0.*

## Mục tiêu học tập

Sau khi hoàn thành bài học này, người học có thể:

- Trình bày được vai trò của trình kiểm kiểu tĩnh trong quy trình thực thi chương trình ViScript.
- Nêu được thứ tự bảy bài học (từ 00 đến 06) và mối liên hệ giữa các bài.
- Xác nhận được bốn kiến thức nền tối thiểu cần có trước khi học các bài tiếp theo: biến, hàm, cấu trúc điều kiện `if`, và danh sách.
- Đọc hiểu được một ví dụ ViScript ngắn có sử dụng `Result`, `Ok`/`Err` và khớp mẫu, ở mức nhận diện ý chính.

## Điều kiện tiên quyết

Bài học này không đòi hỏi nền tảng về lý thuyết kiểu hay trình biên dịch. Tuy nhiên, người học cần nắm bốn khái niệm cơ bản sau.

### 1. Biến và chú thích kiểu

Biến là một tên gắn với một giá trị. Trong ViScript, khai báo biến dùng từ khóa `let`, có thể kèm chú thích kiểu sau dấu `:`.

```vis
let diem: int = 7       # biến tên diem, kiểu int, giá trị là 7
let ten: str = "An"     # biến tên ten, kiểu str, giá trị là "An"
print(diem)             # in ra 7
```

Các ký hiệu cần nhận biết:

- `let`: khai báo biến mới.
- `int`: kiểu số nguyên (ví dụ `7`, `-2`).
- `str`: kiểu chuỗi ký tự (ví dụ `"An"`).
- `:`: phân tách tên biến và kiểu.
- `=`: gán giá trị cho biến.

| Thành phần | Ví dụ | Ý nghĩa |
|---|---|---|
| Tên biến | `diem` | Định danh dùng để tham chiếu giá trị |
| Kiểu | `int` | Tập giá trị hợp lệ của biến |
| Giá trị | `7` | Dữ liệu hiện được gán |

### 2. Hàm

Hàm là một đơn vị tính toán nhận đầu vào và trả về kết quả. Từ khóa `fn` dùng để định nghĩa hàm.

```vis
fn cong(a: int, b: int) -> int:   # hàm cong nhận hai số nguyên, trả về một số nguyên
    a + b                          # biểu thức kết quả
print(cong(1, 2))                  # gọi hàm với đối số 1 và 2, in ra 3
```

Các ký hiệu cần nhận biết:

- `fn`: định nghĩa hàm.
- `->`: chỉ kiểu giá trị trả về.
- Thụt dòng: thân hàm thuộc về định nghĩa hàm phía trên.

### 3. Cấu trúc điều kiện `if`

Cấu trúc `if` lựa chọn nhánh thực thi dựa trên giá trị luận lý (`bool`).

```vis
fn chao(b: bool) -> str:           # bool nhận hai giá trị: true hoặc false
    if b:                          # nếu b đúng
        "Chao"                     #   trả về "Chao"
    else:                          # nếu b sai
        "Tam biet"                 #   trả về "Tam biet"
print(chao(true))                  # in ra: Chao
```

### 4. Danh sách

Danh sách (`list`) là cấu trúc chứa nhiều phần tử cùng kiểu, được viết trong cặp dấu ngoặc vuông.

```vis
let xs: list[int] = [1, 2, 3]      # danh sách gồm ba số nguyên
print(xs.len())                    # len() trả về số phần tử, in ra 3
```

Các ký hiệu cần nhận biết:

- `list[int]`: danh sách các số nguyên.
- `[ ]`: bao quanh các phần tử.
- `,`: phân tách phần tử.
- `len()`: trả về số lượng phần tử.

## Nội dung cốt lõi

### 1. Trình kiểm kiểu tĩnh là gì

Trình kiểm kiểu tĩnh (*static type checker*) là cơ chế kiểm tra tính phù hợp của kiểu dữ liệu **trước khi chương trình được thực thi**. Thay vì chờ chương trình chạy rồi mới phát sinh lỗi, trình kiểm kiểu phân tích mã nguồn và phát hiện các mâu thuẫn kiểu tại thời điểm kiểm tra.

Có thể mô tả quy trình này bằng sơ đồ:

```text
Mã nguồn
    |
    v
+---------------------------+      có lỗi kiểu      +----------------------+
| Trình kiểm kiểu tĩnh      | --------------------> | Từ chối trước khi    |
| (trước khi thực thi)      |                       | chương trình chạy    |
+---------------------------+                       +----------------------+
    |
    | kiểu phù hợp
    v
Chương trình được thực thi
```

Ba thành phần trong tên gọi “trình kiểm kiểu tĩnh” tương ứng với ba ý:

- *static* (tĩnh): kiểm tra diễn ra trước thời điểm chạy.
- *type* (kiểu): đối tượng kiểm tra là kiểu của dữ liệu, chẳng hạn `int` hoặc `str`.
- *checker* (trình kiểm): cơ chế thực hiện việc đối chiếu và báo kết quả.

Ý nghĩa thực tiễn của kiểm tra tĩnh là giảm số lỗi chỉ bị phát hiện muộn ở thời điểm chạy, đồng thời giúp người viết chương trình xác định vị trí sai lệch sớm hơn.

### 2. Vị trí của bộ bài học trong ViScript 0.42.0

Bộ tài liệu học tập gồm bảy bài, đánh số từ 00 đến 06, tập trung vào hành vi của trình kiểm kiểu trong ViScript 0.42.0. Các bài được sắp xếp theo trình tự lập luận: bài trước cung cấp khái niệm nền cho bài sau.

| Bài | Chủ đề | Câu hỏi trọng tâm | Kết quả học tập mong đợi |
|---|---|---|---|
| 00 | Lộ trình học | Cần học gì trước, theo thứ tự nào? | Nắm được lộ trình và kiến thức nền tối thiểu. |
| 01 | Kiểu tĩnh và nhãn lỗi | Vì sao cần phân biệt trạng thái lỗi và trạng thái chưa suy ra được? | Phân biệt được “đã báo lỗi” và “chưa suy ra được”. |
| 02 | Hàm tổng quát và biến kiểu `T` | Hàm tổng quát hoạt động như thế nào? | Hiểu được `fn cong[T]`, biến kiểu `T` và hệ quả của việc mất thông tin kiểu. |
| 03 | `Result`, `Ok`, `Err` | Kiểu kết quả biểu diễn thành công/thất bại ra sao? | Hiểu được cấu trúc `Result`/`Ok`/`Err` và tính hợp lệ kiểu của `Err(...)` khi thành phần `Ok` chưa xác định. |
| 04 | `async`, `await`, `spawn` | Bất đồng bộ ảnh hưởng đến kiểm kiểu như thế nào? | Hiểu được sự khác biệt giữa chờ trực tiếp và nhận kết quả qua tác vụ. |
| 05 | Khớp mẫu và dấu vết | Làm thế nào để lấy giá trị ra khỏi `Ok(x)` an toàn về kiểu? | Hiểu được khớp mẫu và vai trò của dấu vết gắn với biến trong kiểm tra lỗi. |
| 06 | `Unknown` và ngân sách corpus | Làm sao đánh giá cải tiến trình kiểm kiểu mà không gây hồi quy? | Hiểu được sự khác biệt giữa `Unknown` và lỗi kiểu thực sự; hiểu cách dùng kho chương trình mẫu làm ngưỡng đánh giá. |

*Ghi chú thuật ngữ:* “corpus” (phiên âm gần với “co-pớt”) trong bộ bài này chỉ một kho chương trình mẫu dùng để đánh giá hành vi của trình kiểm kiểu. Kho mẫu được nhắc đến gồm 566 chương trình.

### 3. Phương pháp học đề xuất

Để đạt hiệu quả học tập, người học nên tuân theo trình tự sau:

1. Đọc phần giải thích khái niệm trước khi đọc mã nguồn.
2. Khi gặp thuật ngữ tiếng Anh, dựa vào phần giải thích tại chỗ trong bài (ví dụ: *generic* — hàm/kiểu dùng chung cho nhiều kiểu dữ liệu).
3. Đọc ví dụ ViScript theo từng dòng, đối chiếu chú thích với cú pháp.
4. Trả lời các câu tự kiểm tra ngay sau mỗi đoạn để xác nhận mức hiểu tức thời.
5. Hoàn thành bài tập cuối bài trước khi đối chiếu đáp án.
6. Liên hệ ví dụ trong bài với các tệp mã và kiểm thử có thật trong kho mã để tránh học theo suy đoán.

### 4. Những hiểu nhầm thường gặp

1. **“Học trình kiểm kiểu đòi hỏi nền tảng trình biên dịch chuyên sâu.”** Ở mức nhập môn, trọng tâm là hiểu cách trình kiểm kiểu đối chiếu dữ liệu và kiểu. Các trường hợp biên sẽ được giới thiệu dần qua ví dụ.
2. **“Chỉ cần đọc lướt lộ trình là đủ để học tiếp.”** Lộ trình chỉ có giá trị khi người học tự trả lời câu hỏi kiểm tra và làm bài tập. Việc tự dự đoán kết quả trước khi xem đáp án giúp phát hiện lỗ hổng hiểu biết.
3. **“Chưa suy ra được kiểu đồng nghĩa với lỗi kiểu.”** Đây là hai trạng thái khác nhau. Phân biệt này là chủ đề trung tâm của Bài 01 và Bài 06.

## Ví dụ minh hoạ

### Ví dụ 1 — Biến có kiểu tường minh

```vis
let diem: int = 7       # biến tên diem, kiểu int, giá trị là 7
let ten: str = "An"     # biến tên ten, kiểu str, giá trị là "An"
print(diem)             # in ra 7
```

Ví dụ này cho thấy cách khai báo biến với chú thích kiểu. Trình kiểm kiểu có thể dùng thông tin `int` và `str` để đối chiếu các phép dùng biến về sau.

### Ví dụ 2 — Hàm có chữ ký kiểu rõ ràng

```vis
fn cong(a: int, b: int) -> int:   # hàm cong nhận hai số nguyên, trả về một số nguyên
    a + b                          # biểu thức kết quả
print(cong(1, 2))                  # gọi hàm với đối số 1 và 2, in ra 3
```

Hàm `cong` khai báo cả kiểu đầu vào lẫn kiểu đầu ra. Nhờ đó, lời gọi `cong(1, 2)` có thể được kiểm tra tính phù hợp trước khi chạy.

### Ví dụ 3 — Lựa chọn nhánh bằng `if`

```vis
fn chao(b: bool) -> str:           # bool nhận hai giá trị: true hoặc false
    if b:                          # nếu b đúng
        "Chao"                     #   trả về "Chao"
    else:                          # nếu b sai
        "Tam biet"                 #   trả về "Tam biet"
print(chao(true))                  # in ra: Chao
```

Ví dụ minh họa cấu trúc điều kiện và kiểu luận lý `bool`.

### Ví dụ 4 — Danh sách có kiểu phần tử

```vis
let xs: list[int] = [1, 2, 3]      # danh sách gồm ba số nguyên
print(xs.len())                    # len() trả về số phần tử, in ra 3
```

Kiểu `list[int]` cho biết mọi phần tử của danh sách đều là số nguyên. Điều này giúp trình kiểm kiểu phát hiện phần tử sai kiểu.

### Ví dụ 5 — Ví dụ nối các bài sau

Đoạn mã sau gom nhiều khái niệm sẽ được phân tích ở các bài tiếp theo. Ở thời điểm này, người học chỉ cần nhận diện được các thành phần chính.

```vis
fn main():
    let h = fn(x): Ok(x)           # hàm h gói giá trị vào Ok, chưa chú thích kiểu đầu vào
    let Ok(x) = h("s") else e:     # khớp mẫu: lấy giá trị trong Ok ra, gán cho x
        print(e)                   # nếu kết quả là Err thì in e và kết thúc
        return
    print(x)                       # in x ra màn hình, kết quả là: s
```

Những câu hỏi mà các bài sau sẽ lần lượt trả lời:

- Trình kiểm kiểu suy ra kiểu của `x` như thế nào? (Bài 01)
- Hàm `h` chưa có chú thích kiểu thì được xử lý ra sao? (Bài 01, Bài 06)
- `Ok(...)` và `Err(...)` thuộc cấu trúc kiểu nào? (Bài 03)
- Cú pháp `let Ok(x) = ... else ...` có nghĩa gì? (Bài 05)
- Nếu sau đó dùng `x` như một số nguyên `int`, trình kiểm kiểu phải chặn như thế nào? (Bài 05)

## Bài tập/kiểm chứng

### Câu hỏi tự kiểm tra nhanh

1. Trình kiểm kiểu tĩnh hoạt động trước hay sau khi chương trình thực thi?
2. Trong khai báo `let diem: int = 7`, thành phần nào là tên biến, thành phần nào là kiểu, thành phần nào là giá trị?
3. Hàm `cong(1, 2)` trong Ví dụ 2 trả về giá trị nào? Vì sao?
4. Nếu `b` là `false`, hàm `chao` trong Ví dụ 3 trả về chuỗi nào?
5. Trong Ví dụ 5, ý nào liên quan đến Bài 03 và ý nào liên quan đến Bài 05?

### Bài tập cuối bài

**Câu 1.** Phân tích khai báo `let diem: int = 7` thành ba thành phần: tên biến, kiểu, giá trị.

**Câu 2.** Giải thích vì sao lời gọi `cong(1, 2)` trong Ví dụ 2 cho kết quả `3`.

**Câu 3.** Trong Ví dụ 5, hãy chỉ ra thành phần nào minh họa kiểu kết quả `Result`/`Ok`/`Err` và thành phần nào minh họa khớp mẫu.

### Gợi ý đáp án

**Đáp án 1.** Tên biến là `diem`, kiểu là `int` (số nguyên), giá trị là `7`.

**Đáp án 2.** Hàm `cong` nhận hai tham số `a` và `b` kiểu `int`, sau đó trả về biểu thức `a + b`. Với `a = 1` và `b = 2`, kết quả là `3`.

**Đáp án 3.** Biểu thức `Ok(x)` gắn với kiểu kết quả (thành công/thất bại), là nội dung của Bài 03. Cú pháp `let Ok(x) = h("s") else e:` là phép khớp mẫu để lấy giá trị bên trong `Ok`, là nội dung của Bài 05.

### Tiêu chí tự đánh giá

Người học đạt mức hiểu cơ bản của Bài 00 khi có thể:

- Mô tả đúng thời điểm hoạt động của trình kiểm kiểu tĩnh.
- Giải thích được vai trò của chú thích kiểu trong biến và hàm.
- Đọc được các ví dụ ViScript ngắn trong bài và chỉ ra đầu vào, đầu ra, kiểu dữ liệu.
- Nêu đúng thứ tự học từ Bài 00 đến Bài 06.

## Tham chiếu

- [README của bộ tài liệu học tập](README.md) — mục tiêu, phạm vi và cách sử dụng bộ bài học.
- [Bài 01 — Kiểu tĩnh và nhãn `{error}`](01-kieu-tinh-va-loi-error.md) — bài tiếp theo trong lộ trình.
- [Đặc tả từ vựng và ngữ pháp ViScript](../../SPEC-lex.md) — đặc tả ngôn ngữ trong kho mã.
- [Tài liệu bắt đầu nhanh](../guide/getting-started.md) — hướng dẫn cài đặt và chạy ViScript.
- Mã nguồn và bộ kiểm thử của ViScript 0.42.0 trong kho mã này — nguồn sự thật kỹ thuật cho hành vi hiện hành.
- Các tệp ví dụ trong kho mã: `test/sem/generic/cong-int.vis`, `test/sem/result/ok.vis`.
