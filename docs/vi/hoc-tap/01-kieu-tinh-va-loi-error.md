# Bài 01 — Kiểu tĩnh và nhãn `{error}`

*Tài liệu học tập dành cho người mới tiếp cận ViScript 0.49.0.*

## Mục tiêu học tập

Sau khi hoàn thành bài học này, người học có thể:

- Trình bày được khái niệm kiểm kiểu tĩnh và thời điểm cơ chế này phát hiện lỗi.
- Phân biệt được hai ý nghĩa khác nhau của nhãn nội bộ `{error}`: (1) lỗi kiểu đã được xác nhận và đã báo cáo; (2) kiểu chưa suy ra được tại thời điểm kiểm tra.
- Giải thích được vì sao việc dùng chung một nhãn cho hai tình huống trên có thể dẫn đến bỏ sót lỗi hoặc từ chối nhầm chương trình hợp lệ.
- Đọc hiểu được ví dụ trong đó thông tin kiểu còn thiếu ở một vị trí nhưng được bổ sung bởi ngữ cảnh sử dụng.

## Điều kiện tiên quyết

- Đã đọc [Bài 00 — Lộ trình học](00-lo-trinh.md) để nắm bối cảnh chung của bộ tài liệu.
- Có hiểu biết tối thiểu về giá trị và kiểu dữ liệu cơ bản (số nguyên, chuỗi, giá trị logic).
- Có thể đọc các ví dụ mã ViScript ở mức nhập môn; không yêu cầu nền tảng trước về lý thuyết kiểu hoặc trình biên dịch.

## Nội dung cốt lõi

### 1. Kiểm kiểu tĩnh là gì

**Kiểu** (*type*) là phân loại của một giá trị. Một số kiểu cơ bản trong ViScript:

- `int`: số nguyên, ví dụ `7`.
- `str`: chuỗi ký tự, ví dụ `"An"`.
- `bool`: giá trị logic đúng/sai, ví dụ `true` hoặc `false`.

**Kiểm kiểu tĩnh** (*static type checking*) là cơ chế kiểm tra tính tương thích của kiểu **trước khi chương trình được thực thi**. Thay vì đợi chương trình chạy đến vị trí gây lỗi, trình kiểm kiểu chặn lỗi ngay ở pha phân tích.

Có thể hình dung cơ chế này như một bước kiểm tra ở cổng vào: nếu một vị trí được khai báo nhận kiểu `int` nhưng lại được gán giá trị kiểu `str`, chương trình bị từ chối trước khi chạy.

```text
Diễn giải đời thường                 Diễn giải trong lập trình
-----------------------------------  ---------------------------------------
Vị trí yêu cầu đáp án là số          Biến được khai báo kiểu int
Dữ liệu nộp vào là chuỗi "s"         Giá trị gán vào là "s" (kiểu str)
Bị chặn ở bước kiểm tra              Trình kiểm kiểu báo lỗi (ví dụ VS0412)
Chưa được đưa vào thực hiện          Chương trình không được thực thi
```

Ví dụ:

```vis
let n: int = 7        # biến n có kiểu int, nhận giá trị 7 -> hợp lệ
let m: int = "s"      # biến m có kiểu int, nhưng nhận chuỗi "s" -> bị từ chối
print(n)              # dòng này không được thực thi vì chương trình đã bị chặn trước đó
```

Trong ví dụ trên, dòng gán cho `m` bị chặn ở pha kiểm kiểu. Mã lỗi thường gặp cho tình huống không khớp kiểu khi gán/ràng buộc là `VS0412`.

### 2. Nhãn `{error}` là gì

`{error}` không phải cú pháp mà người viết chương trình nhập vào mã nguồn. Đây là nhãn nội bộ do trình kiểm kiểu gán khi không suy ra được kiểu tại một vị trí.

“Suy ra kiểu” (*type inference*) là quá trình trình kiểm kiểu xác định kiểu của biểu thức dựa trên dữ liệu có sẵn. Ví dụ, với `1 + 2`, trình kiểm kiểu suy ra kết quả có kiểu `int`. Ngược lại, với một hàm như `fn(x): Ok(x)`, nếu chưa có thêm ngữ cảnh thì chưa đủ căn cứ để kết luận `x` thuộc kiểu nào.

Điểm cần lưu ý: nhãn `{error}` có thể mang **hai ý nghĩa khác nhau**.

> **Ghi chú về cách hiển thị ở phiên bản hiện hành:** nhãn `{chua-suy}` được dùng để biểu thị trạng thái “chưa suy ra được kiểu”. Do đó, cần phân biệt `{chua-suy}` (chưa đủ thông tin để kết luận) với `{error}` (đã xác nhận có lỗi kiểu). Phần trình bày dưới đây nhấn mạnh sự phân biệt về ngữ nghĩa giữa hai tình huống này.

### 3. Ý nghĩa thứ nhất: lỗi kiểu đã được xác nhận

Trong ý nghĩa này, trình kiểm kiểu đã xác định chắc chắn có lỗi và đã phát sinh chẩn đoán. Nhãn được dùng để đánh dấu vị trí đã xử lý, tránh phát sinh báo lỗi lặp lại cho cùng một nguyên nhân.

```vis
fn main():
    let w: int = "s"   # lỗi kiểu đã xác nhận: khai báo int nhưng gán chuỗi
    print(w)           # không cần phát sinh chẩn đoán thứ hai cho cùng lỗi gốc
```

Nếu cùng một lỗi gốc bị báo lặp nhiều lần, người đọc thông báo lỗi sẽ khó xác định điểm cần sửa.

### 4. Ý nghĩa thứ hai: chưa đủ thông tin để suy ra kiểu

Trong ý nghĩa này, trình kiểm kiểu chưa có đủ căn cứ để kết luận kiểu. Đây không đồng nghĩa với việc chương trình chắc chắn sai; đó là trạng thái “chưa kết luận”.

```vis
fn main():
    let h = fn(x): Ok(x)                        # kiểu của x chưa được xác định tại thời điểm định nghĩa
    let v: list[Result[int, str]] = [h("s")]   # ngữ cảnh sử dụng cung cấp thêm thông tin kiểu
    print(v)
```

Diễn giải:

- `let h = fn(x): Ok(x)`: định nghĩa một hàm ẩn danh (lambda) nhận `x` và gói vào `Ok(x)`. Tại thời điểm định nghĩa, chưa có thông tin cho biết `x` là `int` hay `str`.
- `h("s")`: lời gọi cho thấy đối số là chuỗi `"s"`, nhưng kiểu đầy đủ của giá trị `Result` còn phụ thuộc vào ngữ cảnh đích.
- Nếu trình kiểm kiểu bỏ qua tình trạng “chưa đủ thông tin” một cách không kiểm soát, có thể xuất hiện **lỗi ngầm** (*silent wrong*): chương trình không báo lỗi nhưng kết quả hoặc tính hợp lệ kiểu không đúng như mong đợi.

### 5. Hệ quả của việc dùng chung một nhãn cho hai tình huống

Khi cùng một nhãn được dùng cho cả “đã xác nhận lỗi” và “chưa đủ thông tin”, cơ chế xử lý sẽ rơi vào thế lưỡng nan:

| Cách xử lý đồng nhất | Hệ quả |
|---|---|
| Bỏ qua mọi trường hợp mang nhãn | Lỗi kiểu thực sự có thể bị bỏ lọt (lỗi ngầm). |
| Từ chối mọi trường hợp mang nhãn | Chương trình hợp lệ nhưng chưa đủ thông tin tại một thời điểm trung gian có thể bị từ chối nhầm. |

Do đó, việc phân biệt rõ hai trạng thái là cần thiết: một trạng thái biểu thị lỗi đã xác nhận, trạng thái còn lại biểu thị thông tin kiểu chưa suy ra được.

### 6. Trường hợp chưa suy ra được nhưng vẫn hợp lệ nhờ ngữ cảnh

Không phải mọi tình huống thiếu thông tin ban đầu đều là lỗi. Trình kiểm kiểu có thể thu nhận thêm dữ kiện từ ngữ cảnh sử dụng.

```vis
let v = Err("e")                       # chỉ xác định được phần Err là str
let xs: list[Result[int, str]] = [v]   # ngữ cảnh đích cho biết toàn bộ kiểu là Result[int, str]
print(xs)                              # kết quả: [Err(e)]
```

Trong ví dụ này, riêng `Err("e")` chưa cho biết kiểu của nhánh `Ok`. Tuy nhiên, khi giá trị được đặt vào một ngữ cảnh có kiểu đích rõ ràng là `list[Result[int, str]]`, trình kiểm kiểu có đủ thông tin để xác nhận biểu thức là hợp lệ.

```text
Chỉ xét riêng Err("e")                Khi có ngữ cảnh kiểu đích
+----------------------+             +----------------------------------+
| Nhánh Err: str       |             | Nhánh Err: str (đã biết)         |
| Nhánh Ok:  chưa rõ   |  -------->  | Nhánh Ok:  int (ngữ cảnh cung cấp)|
+----------------------+             +----------------------------------+
  Chưa đủ thông tin                    Đủ thông tin, biểu thức hợp lệ
```

## Ví dụ minh hoạ

### Ví dụ A — Lỗi kiểu được phát hiện trước khi chạy

```vis
let n: int = 7
let m: int = "s"
print(n)
```

**Phân tích:** `m` được khai báo kiểu `int` nhưng nhận chuỗi `"s"`. Trình kiểm kiểu phát hiện mâu thuẫn kiểu ở pha kiểm tra và từ chối chương trình trước khi thực thi.

### Ví dụ B — Kiểu chưa xác định tại điểm định nghĩa, được làm rõ ở điểm sử dụng

```vis
fn main():
    let h = fn(x): Ok(x)
    let v: list[Result[int, str]] = [h("s")]
    print(v)
```

**Phân tích:** tại thời điểm định nghĩa `h`, kiểu của `x` chưa được xác định. Khi `h("s")` được dùng trong ngữ cảnh yêu cầu phần tử thuộc `list[Result[int, str]]`, trình kiểm kiểu có thêm dữ kiện để đánh giá tính tương thích.

### Ví dụ C — Thông tin còn thiếu được bổ sung bởi kiểu đích

```vis
let v = Err("e")
let xs: list[Result[int, str]] = [v]
print(xs)
```

**Phân tích:** `Err("e")` tự thân chưa xác định kiểu của nhánh `Ok`. Kiểu đích `list[Result[int, str]]` cung cấp thông tin còn thiếu, nên biểu thức được chấp nhận.

## Bài tập/kiểm chứng

### Câu hỏi tự kiểm tra

1. Trình kiểm kiểu tĩnh phát hiện lỗi vào thời điểm nào: trước khi chạy hay trong khi chạy?
2. Nhãn `{error}` có phải là cú pháp do người lập trình viết trong mã nguồn hay không?
3. Nếu một biến được khai báo `int` nhưng nhận giá trị `"s"`, đây là tình huống “lỗi đã xác nhận” hay “chưa đủ thông tin”?

### Bài tập

**Bài 1.** Trình kiểm kiểu ghi nhận “vị trí này yêu cầu `int` nhưng nhận chuỗi `"s"`”. Tình huống này thuộc ý nghĩa nào của nhãn `{error}`? Vì sao?

**Bài 2.** Hàm `fn(x): Ok(x)` mới được định nghĩa và chưa có ngữ cảnh sử dụng. Trình kiểm kiểu đã có đủ căn cứ để kết luận kiểu của `x` chưa? Nên xử lý thế nào?

**Bài 3.** Giải thích vì sao việc dùng chung một nhãn cho “lỗi đã xác nhận” và “chưa đủ thông tin” có thể gây ra cả lỗi ngầm lẫn từ chối nhầm.

### Gợi ý đáp án

**Đáp án 1.** Thuộc ý nghĩa “lỗi kiểu đã được xác nhận”. Có đủ căn cứ để kết luận mâu thuẫn kiểu: kiểu kỳ vọng là `int`, giá trị cung cấp là chuỗi.

**Đáp án 2.** Chưa đủ căn cứ. Trình kiểm kiểu cần giữ trạng thái chưa kết luận và chỉ xác định kiểu khi có thêm dữ kiện từ ngữ cảnh sử dụng hoặc từ các ràng buộc khác.

**Đáp án 3.** Nếu bỏ qua tất cả các trường hợp mang nhãn, các lỗi thực sự có thể không bị báo cáo. Nếu từ chối tất cả, các trường hợp chỉ mới thiếu thông tin trung gian cũng bị chặn dù có thể hợp lệ khi có thêm ngữ cảnh. Vì hai tình huống đòi hỏi cách xử lý khác nhau, chúng cần được phân biệt.

## Tham chiếu

- [Bài 00 — Lộ trình học](00-lo-trinh.md)
- [Mục lục học tập ViScript](README.md)
- [Đặc tả từ vựng và ngữ pháp ViScript](../../SPEC-lex.md)
- Mã nguồn và bộ kiểm thử của ViScript 0.49.0 trong kho mã này (nguồn sự thật kỹ thuật cho hành vi hiện hành).
