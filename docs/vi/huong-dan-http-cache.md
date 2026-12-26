<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Bộ nhớ đệm HTTP với ETag và phản hồi 304

## Mục tiêu

Tài liệu này trình bày cách triển khai cơ chế xác thực lại (revalidation) cho tài nguyên HTTP trong ViScript v0.53.0 bằng `ETag` mạnh và mã trạng thái `304 Not Modified`. Mục tiêu kỹ thuật gồm:

- Giảm dung lượng phản hồi và chi phí xử lý phía máy khách khi nội dung không thay đổi.
- Sinh định danh phiên bản nội dung (`ETag`) ổn định từ chính nội dung được trả về.
- Xử lý đúng tiêu đề `If-None-Match` trong các trường hợp phổ biến: một thẻ, danh sách thẻ, và ký hiệu `*`.

## Phạm vi

Tài liệu áp dụng cho máy chủ HTTP dựng bằng `std/http` (`http.serve`, `http.resp`) trong ViScript v0.53.0, với các đặc điểm sau:

- Áp dụng cho phản hồi có thân nội dung xác định được trước khi gửi (ví dụ chuỗi/bytes đã dựng xong).
- Minh họa cơ chế `ETag` mạnh (strong ETag) dựa trên hàm băm SHA-256 từ `std/crypto`.
- Bao gồm thiết lập tiêu đề `Cache-Control` và lưu ý về `Vary`.

Ngoài phạm vi:

- Đặc tả đầy đủ của HTTP Caching (RFC 9110/9111) và mọi biến thể thương lượng nội dung.
- Cấu hình bộ nhớ đệm của reverse proxy/CDN cụ thể.
- Cơ chế vô hiệu hóa bộ nhớ đệm phân tán, khóa phiên bản, hoặc lưu trữ ETag bền vững.

## Điều kiện tiên quyết

Người đọc cần chuẩn bị:

- Môi trường ViScript v0.53.0 có thể chạy chương trình bằng `vis run`.
- Kiến thức cơ bản về mô hình xử lý yêu cầu/phản hồi của `std/http` (hàm xử lý nhận `req`, trả về `http.resp(...)`).
- Công cụ `curl` để quan sát tiêu đề và mã trạng thái HTTP.
- Các mô-đun thư viện chuẩn được sử dụng trong ví dụ: `std/crypto`, `std/http`, `std/map`, `std/str`.

## Cơ chế/thiết kế

### 1. Sinh ETag mạnh từ nội dung

ETag mạnh là một giá trị thẻ (entity-tag) được đặt trong cặp dấu ngoặc kép. Với cùng một nội dung, giá trị ETag phải ổn định qua các lần tính toán; với nội dung khác nhau, giá trị ETag phải khác nhau (trong giới hạn thực tiễn của hàm băm).

Ví dụ dưới đây dùng SHA-256 (biểu diễn hex) của **đúng chuỗi byte** sẽ gửi cho máy khách:

```python
use std/crypto

fn etag(body: str) -> str:
    "\"" + crypto.sha256(body) + "\""
```

Nguyên tắc thiết kế:

- Không đưa yếu tố ngẫu nhiên hoặc thời gian vào phép băm; ETag phải **ổn định** giữa hai lần đọc cùng nội dung.
- Phải băm trên nội dung cuối cùng được gửi. Nếu nội dung bị định dạng/escape sau khi băm, ETag sẽ không còn phản ánh đúng biểu diễn phản hồi.
- ETag yếu có dạng `W/"..."` cho phép sai khác không đáng kể (ví dụ nén hoặc biến đổi biểu diễn). Ví dụ này dùng ETag mạnh, do đó giá trị `W/"..."` **không được coi là khớp** và máy khách sẽ nhận phản hồi `200` với nội dung mới.

### 2. Đối chiếu tiêu đề `If-None-Match`

Tiêu đề `If-None-Match` có thể mang một thẻ, một danh sách thẻ phân tách bởi dấu phẩy, hoặc ký hiệu `*` (khớp mọi biểu diễn hiện có). Khi so khớp, cần chuẩn hóa khoảng trắng ở hai đầu từng phần tử.

```python
use std/map
use std/str

fn khop(inm: str, tag: str) -> bool:
    if inm == "*":
        return true
    for p in str.split(inm, ","):
        if str.trim(p) == tag:
            return true
    false
```

Ghi chú:

- Phép so khớp trong ví dụ là so sánh chuỗi tuyệt đối sau khi `trim` từng phần tử.
- Ví dụ không thực hiện chuẩn hóa tiền tố `W/`; vì vậy ETag yếu không khớp với ETag mạnh.
- Trường hợp danh sách có khoảng trắng sau dấu phẩy (ví dụ `"a", "b"`) được xử lý nhờ `str.trim`.

### 3. Ngữ nghĩa phản hồi 200 và 304

Khi ETag hiện tại khớp với `If-None-Match`, máy chủ trả `304 Not Modified`:

- Phản hồi `304` **không có thân nội dung**.
- Máy chủ vẫn nên gửi `ETag` và `Cache-Control` để máy khách cập nhật siêu dữ liệu bộ nhớ đệm.
- `Content-Length: 0` được runtime xử lý; trình xử lý không cần tự gán thủ công.

Khi không khớp, máy chủ trả `200` cùng thân nội dung và các tiêu đề bộ nhớ đệm tương ứng.

### 4. Tiêu đề `Cache-Control` và `Vary`

Lựa chọn chính sách bộ nhớ đệm cần phù hợp với tính chất dữ liệu:

- `public, max-age=60`: cho phép bộ nhớ đệm dùng chung lưu trong 60 giây.
- `private`: phù hợp với nội dung riêng tư theo người dùng/phiên.
- `no-cache`: cho phép lưu nhưng **bắt buộc** xác thực lại (ví dụ bằng ETag) trước khi dùng; không đồng nghĩa với "không lưu".
- `no-store`: không lưu phản hồi (dữ liệu nhạy cảm); không nên phát hành ETag cho loại phản hồi này.

Khi nội dung thay đổi theo tiêu đề yêu cầu, cần khai báo `Vary` để tránh bộ nhớ đệm trộn nhầm biến thể:

- `Vary: Accept-Encoding`: cần thiết khi phía trước có proxy nén theo `Accept-Encoding`. Dù `http.serve` không tự nén phản hồi, proxy phía trước vẫn có thể nén.
- `Vary: Authorization` hoặc `Vary: Cookie`: dùng khi nội dung phụ thuộc phiên; cân nhắc tách bộ nhớ đệm hoặc dùng `private`.

## Triển khai

Ví dụ sau dựng một máy chủ tối giản: tính ETag từ nội dung, so `If-None-Match`, và trả `304` hoặc `200`.

```python
use std/crypto
use std/http
use std/map
use std/str

fn etag(body: str) -> str:
    "\"" + crypto.sha256(body) + "\""

fn khop(inm: str, tag: str) -> bool:
    if inm == "*":
        return true
    for p in str.split(inm, ","):
        if str.trim(p) == tag:
            return true
    false

fn main():
    let xu_ly = fn(req):
        let hs = map.get_or(req, "headers", {})
        let inm = map.get_or(hs, str.lower("If-None-Match"), "")
        let duong = map.get_or(req, "path", "/")
        let body = "nội dung của " + duong
        let tag = etag(body)
        let hd = {"ETag": tag, "Cache-Control": "public, max-age=60"}
        if khop(inm, tag):
            http.resp(304, hd, "")
        else:
            http.resp(200, hd, body)
    match http.serve("127.0.0.1:18091", xu_ly):
        Ok(_): print("kết thúc")
        Err(e): print("server: " + e.message)
```

Điểm cần quan sát trong triển khai:

- Giá trị `If-None-Match` được đọc từ bản đồ tiêu đề yêu cầu bằng khóa chữ thường (`str.lower("If-None-Match")`).
- Nội dung phản hồi (`body`) được xác định trước, sau đó mới tính `tag` từ chính `body` đó.
- Cả nhánh `304` và `200` đều trả về `ETag` và `Cache-Control`.

## Kiểm thử/kiểm chứng

### Kịch bản chạy thử bằng `curl`

```bash
vis run --no-strict-caps main.vis > /tmp/cache.log 2>&1 &
SRV=$!
sleep 1
curl -sS -D - -o /dev/null http://127.0.0.1:18091/a | grep -i 'etag\|cache-control'
TAG=$(curl -sS -D - -o /dev/null http://127.0.0.1:18091/a | awk -F': ' 'tolower($1)=="etag"{print $2}' | tr -d '\r')
curl -sS -o /dev/null -w '%{http_code}\n' -H "If-None-Match: $TAG" http://127.0.0.1:18091/a   # 304
curl -sS -o /dev/null -w '%{http_code}\n' -H 'If-None-Match: *' http://127.0.0.1:18091/a       # 304
curl -sS -o /dev/null -w '%{http_code}\n' -H 'If-None-Match: "khac"' http://127.0.0.1:18091/a  # 200
curl -sS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:18091/b                                # 200
kill $SRV
```

Kỳ vọng kiểm chứng:

- Lần đầu truy vấn `/a` trả `200` và có tiêu đề `ETag`, `Cache-Control`.
- Truy vấn `/a` với `If-None-Match` đúng bằng `ETag` vừa nhận trả `304`.
- Truy vấn `/a` với `If-None-Match: *` trả `304`.
- Truy vấn `/a` với ETag không khớp trả `200`.
- Truy vấn tài nguyên khác (`/b`) cho ETag/nội dung khác và trả `200`.

### Bài tập đề xuất

1. Bổ sung `Last-Modified` (ví dụ lấy từ `fs.modified`) và trả `304` khi điều kiện `If-Modified-Since` thỏa mãn.
2. Chỉ phát hành ETag cho phương thức `GET`/`HEAD`; với `HEAD` không trả thân nội dung nhưng vẫn giữ tiêu đề.
3. Thiết lập `Cache-Control: private, max-age=0, must-revalidate` cho trang phụ thuộc cookie phiên.
4. Đo lường mức tiết kiệm byte: so sánh 100 yêu cầu lặp lại có `If-None-Match` với 100 yêu cầu nhận `200` (dùng `curl -w`).

## Giới hạn và lưu ý an toàn

- **Tính nhất quán ETag-nội dung**: ETag phải được tính trên đúng chuỗi trả về. Việc băm bản nháp rồi chỉnh sửa/định dạng sau đó sẽ gây sai lệch xác thực.
- **Phản hồi 304 không có thân**: cần trả `http.resp(304, hd, "")`. Gửi thân nội dung kèm `304` là sai ngữ nghĩa giao thức.
- **Thiếu siêu dữ liệu trong 304**: phản hồi `304` nên vẫn kèm `ETag` (và `Cache-Control`) để máy khách cập nhật trạng thái bộ nhớ đệm.
- **ETag yếu và ETag mạnh**: ví dụ hiện tại không chấp nhận `W/"..."`. Nếu cần hỗ trợ ETag yếu, phải định nghĩa rõ quy tắc bỏ tiền tố `W/` và ngữ nghĩa so khớp.
- **Chuẩn hóa danh sách `If-None-Match`**: cần `trim` từng phần tử để tránh lỗi do khoảng trắng sau dấu phẩy.
- **ETag không phải cơ chế bảo mật**: ETag chỉ là định danh phiên bản biểu diễn; nó không bảo vệ bí mật và có thể làm lộ thông tin "nội dung không đổi". Không dùng ETag làm token xác thực.
- **Phạm vi phương thức**: cơ chế điều kiện theo ETag thường áp dụng cho `GET`/`HEAD`. Với `POST`/`PUT` và các phương thức khác, cần xử lý theo ngữ nghĩa riêng.
- **Tài nguyên biến thiên liên tục**: nếu nội dung đổi ở mọi yêu cầu, ETag sẽ đổi liên tục và lợi ích bộ nhớ đệm gần như bằng không; cơ chế này phù hợp hơn với tài nguyên ổn định (tệp tĩnh, cấu hình, trang tổng hợp theo chu kỳ).
- **Nhiều tiến trình/phiên bản triển khai**: cùng nội dung phải sinh cùng ETag. Không đưa định danh tiến trình (PID) hoặc thời điểm khởi động vào phép tính ETag.

## Tài liệu liên quan

- [`xu-ly-http.md`](xu-ly-http.md) — mục §8 (máy chủ HTTP và các mẫu phản hồi).
- [`huong-dan-http-router.md`](huong-dan-http-router.md) — tổ chức nhiều tuyến (route) cho máy chủ HTTP.
- [`xu-ly-rand-va-bam.md`](xu-ly-rand-va-bam.md) — hướng dẫn sử dụng `crypto.sha256` và các hàm băm liên quan.
