<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Bắt đầu nhanh trên web

Trang này là bản web của tài liệu "Bắt đầu nhanh với ViScript": khác biệt duy nhất là **không cần cài đặt máy**. Bạn viết mã ngay trong ô soạn thảo của trang Chơi/Chạy code và bấm **Chạy**, chương trình chạy trong trình duyệt của chính bạn, không gửi lên máy chủ.

## 1. Chương trình đầu tiên (30 giây)

Đọc đoạn mã trong khung dưới đây rồi bấm nút **▶** trong khung mã:

```vis embed title="Thử ngay trên trang này"
let name = "ViScript"
print("Xin chào, {name}!")
```

Kết quả mong đợi ở khung **stdout**:

```
Xin chào, ViScript!
```

Hai điều cần để ý ngay từ chương trình đầu tiên:

- `{name}` trong chuỗi là **nội suy**: giá trị của biến `name` được chèn thẳng vào trong dấu ngoặc kép, không cần tiền tố `f` như Python.
- `print(...)` in ra một dòng; muốn in nhiều giá trị thì truyền nhiều đối số cách nhau bằng dấu cách, ví dụ `print("n=", 42)`.

Thử ngay: đổi chữ `ViScript` trong dòng `let name = ...` thành tên của bạn rồi chạy lại.

> Trang này chỉ có các ví dụ ngắn. Muốn gõ từng dòng và giữ trạng thái giữa các lượt, mở [REPL ở cuối Sân chơi](../playground.html#repl) - bản web của `vis repl` trên máy thật. Muốn sửa cả chương trình rồi chạy, dùng ô soạn thảo ở [Sân chơi](../playground.html).

## 2. Thêm một hàm nhỏ

Biểu thức cuối cùng trong thân hàm là giá trị trả về, không cần `return`:

```vis embed title="Hàm đầu tiên của bạn"
fn square(x: int) -> int:
    x * x

print(square(7))
```

Kết quả:

```
49
```

Muốn đi tiếp theo thứ tự có sẵn, hãy mở **Học theo tour**: 20 bài chạy được ngay, từ `print` đầu tiên tới trait và impl ở bài cuối.

## 3. Đọc kết quả chạy

Trang playground tách kết quả thành ba phần:

| Khung | Ý nghĩa |
|---|---|
| **stdout** | Những gì chương trình `print` ra |
| **stderr / chẩn đoán** | Lỗi cú pháp, lỗi kiểu hoặc lỗi lúc chạy, thường có dạng `Dòng X, cột Y: error VSxxxx: …` |
| **exit** | Mã thoát của chương trình, kèm thời gian chạy |

Mã thoát thường gặp:

| Mã | Ý nghĩa |
|---|---|
| `0` | Chạy sạch |
| `1` | `main` trả `Result.Err` (lỗi dự kiến do chương trình tự báo) |
| `2` | Lỗi cú pháp/kiểu trước khi chạy, hoặc dùng tới tính năng bản web không có (`VS0604`) |
| `101` | Trap lúc chạy: `assert` thất bại, chia cho 0, chỉ số ngoài phạm vi, tràn `i64`, vượt ngân sách |

Bảng đầy đủ và cách sửa từng lỗi hay gặp nằm ở trang **Lỗi thường gặp**.

## 4. Giới hạn của bản web - biết trước để khỏi ngạc nhiên

Ở đây bạn đang học bằng một bản thu hẹp của ViScript, chạy trong tab trình duyệt:

- **Không có tệp, mạng, tiến trình ngoài, cơ sở dữ liệu**: `std.fs`, `std.net`, `std.proc`, `std.sqlite` bị từ chối (thường là `VS0604`). Dữ liệu của mọi bài tour đều nằm sẵn trong bộ nhớ.
- **Widget nhúng không có tham số dòng lệnh**: thân nguồn gửi cho máy ảo chính là chương trình của bạn; widget trên tour/guide này không có ô truyền `args`. Sân chơi đầy đủ (`playground.html`) có ô `stdin` để gõ dữ liệu đầu vào.
- **Mỗi lượt chạy có trần thời gian** (mặc định 10 giây): vòng lặp vô hạn sẽ bị dừng và Worker được tạo lại, hãy sửa điều kiện lặp rồi chạy lại.
- **Đầu ra rất dài bị cắt**: mỗi luồng (stdout/stderr) chỉ hiển thị tối đa 256 KiB đầu và trang sẽ ghi "bị cắt" khi vượt.
- **Nhiều lỗi độc lập được báo cùng lúc**: parser thu hồi theo câu lệnh; sửa các lỗi được báo rồi chạy lại để xem lỗi còn sót (nếu có).

Khi muốn chạy tệp thật, dùng thư viện chuẩn đầy đủ hoặc tạo dự án, hãy cài `visup` ở máy thật theo tài liệu gốc. Phần cài đặt máy được lược bỏ ở trang web này có chủ ý.

## 5. Học tiếp

- **Học theo tour**: 20 bài có thứ tự, mỗi bài bấm một nút là chạy ngay.
- **Tra cứu**: cú pháp rút gọn để đối chiếu nhanh khi đang viết.
- **Lỗi thường gặp**: bảng mã thoát và cách sửa các lỗi phổ biến nhất.

---
