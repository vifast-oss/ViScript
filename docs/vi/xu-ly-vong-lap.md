<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Xử lý vòng lặp trong ViScript

## Mục tiêu

Tài liệu này trình bày một cách có hệ thống các cấu trúc điều khiển lặp trong ViScript phiên bản 0.91.0. Nội dung tập trung vào cú pháp, ngữ nghĩa thực thi, phạm vi ràng buộc của biến vòng, cũng như các mẫu lập trình thường gặp khi xử lý duyệt tuần tự.

## Phạm vi

Tài liệu bao gồm các cấu trúc `for`, `while`, `loop` và hai lệnh điều khiển luồng `break`, `continue`. Phạm vi thảo luận cũng bao gồm biểu thức khoảng (`a..b`, `a..=b`) và hành vi duyệt trên các kiểu dữ liệu có thể lặp như danh sách, ánh xạ, tập hợp, chuỗi và luồng.

Các chủ đề sau nằm ngoài phạm vi của tài liệu:

- Nhãn vòng lặp (`ten: for/while/loop`) và `break ten`/`continue ten` (từ `v0.91.0`, `ADR-125`).
- Cấu trúc `for … else`.
- Các thao tác biến đổi danh sách chuyên sâu (xem tài liệu về xử lý danh sách).
- Cơ chế đối sánh mẫu `match` (xem tài liệu về kiểu và `match`).

## Cấu trúc điều khiển lặp

### Vòng lặp `for` và biểu thức khoảng

Câu lệnh `for` duyệt lần lượt các phần tử của một biểu thức có thể lặp. Với số nguyên, ViScript hỗ trợ hai dạng biểu thức khoảng:

- `a..b`: khoảng nửa mở, bao gồm `a` và không bao gồm `b`. Ví dụ, `0..3` sinh dãy `0, 1, 2`.
- `a..=b`: khoảng đóng hai đầu, bao gồm cả `a` và `b`. Ví dụ, `0..=3` sinh dãy `0, 1, 2, 3`.

Hai biên của khoảng phải có kiểu `int`. Biểu thức khoảng với biên kiểu thực, chẳng hạn `0.0..3.0`, bị từ chối với mã lỗi `VS0414`. Khoảng giảm như `3..0` cho kết quả rỗng và không tự động đảo chiều. ViScript không hỗ trợ cú pháp bước nhảy dạng `a..b..c`; dạng này bị từ chối với mã lỗi `VS0201`.

```python
fn main():
    for i in 0..3:
        print(i)
    for i in 0..=3:
        print(i)
```

### Vòng lặp `while`

Câu lệnh `while` lặp lại thân vòng khi điều kiện có giá trị `bool` là đúng. Cấu trúc này phù hợp khi số lần lặp không cố định hoặc khi điều kiện dừng được đánh giá tự nhiên ở đầu mỗi lượt.

```python
fn main():
    var i = 0
    while i < 6:
        i += 1
        if i == 2:
            continue
        if i == 4:
            break
        print(i)
```

### Vòng lặp `loop`

Câu lệnh `loop` tạo một vòng lặp vô hạn cho đến khi gặp `break`. Cấu trúc này thích hợp khi điều kiện dừng nằm ở giữa thân vòng hoặc phụ thuộc vào nhiều bước tính toán trung gian.

```python
fn main():
    var i = 0
    loop:
        i += 1
        if i > 3:
            break
        print(i)
```

### Lệnh `break` và `continue`

- `break` kết thúc vòng lặp gần nhất bao quanh nó.
- `continue` bỏ qua phần còn lại của lượt hiện tại và chuyển sang lượt kế tiếp.

Khi sử dụng `continue` trong `while`, cần đảm bảo lệnh cập nhật biến điều khiển được thực hiện trước `continue`; nếu không, vòng lặp có thể trở thành vô hạn.

Lệnh `return` trong thân vòng thoát khỏi toàn bộ hàm chứa vòng lặp đó, không chỉ thoát khỏi vòng. Trong ngữ cảnh `test fn`, `return` kết thúc ca kiểm thử ngay lập tức; ca kiểm thử vẫn được xem là thành công nếu chưa có khẳng định nào thất bại.

## Phạm vi duyệt và snapshot

### Các kiểu dữ liệu có thể duyệt

Câu lệnh `for` có thể duyệt các kiểu dữ liệu sau:

- **Danh sách (`list`)**: duyệt theo thứ tự phần tử.
- **Chuỗi (`str`)**: duyệt theo thứ tự chuỗi.
- **Tập hợp (`set`)**: duyệt theo thứ tự chèn.
- **Luồng (`stream`)**: duyệt theo cơ chế lười (lazy), theo thứ tự do luồng cung cấp.
- **Ánh xạ (`map`)**: duyệt theo thứ tự chèn.

Khi duyệt ánh xạ, có hai dạng thường dùng:

- `for (k, v) in m`: nhận đồng thời khóa và giá trị.
- `for e in m`: nhận một tuple dạng `[k, v]` cho mỗi mục.

Cần lưu ý rằng tuple không hỗ trợ truy cập chỉ số theo cú pháp `e[0]`; cách viết này bị từ chối với mã lỗi `VS0412`. Do đó, khi cần cả khóa và giá trị, nên dùng dạng giải nén `(k, v)`.

Nếu biểu thức sau `in` không phải là khoảng hoặc một tập hợp có thể duyệt (ví dụ `for i in 3`), trình biên dịch báo lỗi `VS0412`.

```python
fn main():
    for x in [10, 20, 30]:
        print(x)
    for (k, v) in {"b": 2, "a": 1}:
        print("{k}={v}")
```

### Thứ tự duyệt

Thứ tự duyệt được xác định bởi kiểu dữ liệu nguồn. Đối với `map` và `set`, thứ tự duyệt là thứ tự chèn, không phải thứ tự sắp xếp theo khóa hay theo giá trị. Đối với `stream`, việc duyệt diễn ra lười, tức là phần tử được lấy dần khi vòng lặp yêu cầu.

### Ảnh chụp (snapshot) khi duyệt danh sách

Khi thực thi `for x in xs` trên danh sách, ViScript chụp trạng thái duyệt tại thời điểm bắt đầu vòng lặp. Vì vậy, việc gọi `xs.push(...)` trong thân vòng không làm tăng số lượt lặp của vòng hiện tại. Tuy nhiên, các thay đổi đối với danh sách gốc vẫn được tích lũy và có hiệu lực sau vòng lặp.

```python
fn main():
    var xs = [1, 2, 3]
    for x in xs:
        xs.push(99)
        print(x)
    print(xs)
```

### Phạm vi của biến vòng

Biến vòng trong `for` được ràng buộc theo cơ chế bất biến (`let`). Do đó, phép gán lại cho biến vòng trong thân vòng bị từ chối với mã lỗi `VS0413`. Ngoài ra, biến vòng chỉ có hiệu lực trong phạm vi vòng lặp; việc sử dụng biến vòng bên ngoài vòng bị từ chối với mã lỗi `VS0301`.

## Mẫu lập trình thường gặp

### Đếm tăng, đếm giảm và bước nhảy

Với dãy số tăng liên tiếp, biểu thức khoảng là lựa chọn trực tiếp. Với nhu cầu đếm giảm hoặc bước nhảy, nên dùng `while` để kiểm soát rõ ràng biến điều khiển.

```python
fn main():
    # Đếm tăng: 0, 1, 2
    for i in 0..3:
        print(i)

    # Khoảng giảm là rỗng: không in giá trị nào
    for i in 3..0:
        print(i)

    # Bước nhảy bằng while: 0, 2, 4
    var i = 0
    while i < 6:
        print(i)
        i += 2
```

### Duyệt danh sách và ánh xạ

```python
fn main():
    var xs = [10, 20, 30]
    for x in xs:
        print(x)

    var m = {"b": 2, "a": 1}
    for (k, v) in m:
        print("{k}={v}")
```

### Thoát sớm và tìm kiếm với cờ

ViScript không có cấu trúc `for … else`. Khi cần xác định việc "có tìm thấy hay không", nên dùng biến cờ kiểu `var` và cập nhật cờ khi thỏa điều kiện.

```python
fn main():
    var found = false
    for x in [3, 5, 8, 9]:
        if x % 2 == 0:
            found = true
            break
    if found:
        print("tim_thay")
    else:
        print("khong_tim_thay")
```

### Vòng lặp lồng nhau

Lệnh `break` và `continue` không nhãn tác động lên vòng lặp gần nhất. Từ `v0.91.0` (`ST-1709`, `ADR-125`), ViScript hỗ trợ nhãn vòng lặp: đặt `ten: for ...`, `ten: while ...` hoặc `ten: loop:` rồi dùng `break ten` / `continue ten` để thoát hoặc tiếp tục vòng theo nhãn. Nhãn phải đang mở trong cùng hàm; nhãn lạ bị báo lỗi tĩnh (`VS0412`). `defer`/`scope` trong vòng bị thoát vẫn chạy đúng LIFO như `break` thường.

```python
fn main():
    var dung = false
    for i in 0..3:
        for j in 0..3:
            if j == 1:
                dung = true
                break
            print("{i},{j}")
        if dung:
            break
```

## Trường hợp biên/giới hạn

| Tình huống | Hành vi | Khuyến nghị |
|---|---|---|
| `0..n` | Không bao gồm `n` | Dùng `0..=n` khi cần bao gồm biên phải. |
| Khoảng giảm (`3..0`) | Cho dãy rỗng, không tự đảo chiều | Dùng `while` và tự cập nhật biến điều khiển. |
| Bước nhảy (`a..b..c`) | Không được hỗ trợ (`VS0201`) | Dùng `while` với phép cập nhật tường minh. |
| `break`/`continue` trong vòng lồng | Chỉ tác động lên vòng gần nhất | Dùng biến cờ `var` để thoát nhiều tầng. |
| `continue` trong `while` trước khi cập nhật biến | Có nguy cơ vòng lặp vô hạn | Đặt lệnh cập nhật biến trước `continue` hoặc thiết kế lại luồng điều khiển. |
| Sửa danh sách trong `for` | Số lượt duyệt dựa trên snapshot lúc bắt đầu; thay đổi vẫn tích lũy vào danh sách gốc | Không dựa vào `push` trong vòng để kéo dài vòng hiện tại. |
| Duyệt `map` bằng `for e in m` | `e` là tuple `[k, v]`; không truy cập được bằng `e[0]` (`VS0412`) | Dùng `for (k, v) in m`. |
| Gán lại biến vòng | Bị từ chối (`VS0413`) | Dùng biến `var` riêng nếu cần tích lũy trạng thái. |
| Dùng biến vòng ngoài vòng | Bị từ chối (`VS0301`) | Khai báo biến ngoài vòng khi cần dùng sau khi lặp. |
| `for … else` | Không được hỗ trợ | Dùng biến cờ để biểu diễn kết quả tìm kiếm. |
| Cú pháp một dòng `if c: a; b` | Bị từ chối (`VS0201`) | Viết khối nhiều dòng với thụt lề rõ ràng. |
| Kiểm tra thành viên `in`/`not in` | Hỗ trợ với `list`, `set`, `map`, `str`, `range`; `not x in xs` được hiểu là `not (x in xs)` | Không viết chuỗi so sánh như `1 in xs in ys` (`VS0201`). |
| Sai kiểu trong phép `in` | Vế trái sai kiểu: `VS0412`; vế phải là `int`: `VS0414`; range có biên thực: `VS0416` | Kiểm tra kiểu toán hạng trước khi kiểm tra thành viên. |
| So sánh với `None` | Không có cú pháp `is` theo phong cách Python | Dùng `==`, `match` hoặc toán tử `??` tùy ngữ cảnh. |

## Tham chiếu

- [Xử lý danh sách](xu-ly-danh-sach.md)
- [Xử lý kiểu và `match`](xu-ly-kieu-va-match.md)
- [Hàm, mô-đun và xử lý lỗi](xu-ly-ham.md)
- [Các tính năng nổi bật](guide/tour.md)
- [Đặc tả từ vựng và cú pháp](../SPEC-lex.md)
