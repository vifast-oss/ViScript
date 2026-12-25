<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Kiểm định dữ liệu JSON đầu vào cho API

## Mục tiêu

Tài liệu này trình bày một phương pháp kiểm định (validation) dữ liệu JSON đầu vào trước khi xử lý hoặc lưu trữ, đồng thời quy ước phản hồi lỗi có cấu trúc để phía máy khách có thể diễn giải một cách máy móc. Mục tiêu cụ thể là đảm bảo dữ liệu chỉ được chấp nhận khi thỏa các ràng buộc cú pháp và ngữ nghĩa đã định nghĩa.

## Phạm vi

- Áp dụng cho tuyến `POST /users` với các ràng buộc tối thiểu: trường `ten` không rỗng sau khi loại bỏ khoảng trắng đầu/cuối và có độ dài không vượt quá 100 ký tự; trường `tuoi` thuộc miền `1..150`.
- Quy ước mã trạng thái HTTP:
  - `400`: thân yêu cầu không phải JSON hợp lệ.
  - `422`: thân yêu cầu là JSON hợp lệ nhưng vi phạm ràng buộc ngữ nghĩa.
  - `201`: dữ liệu hợp lệ và được chấp nhận.
- Quy ước hình dạng lỗi: đối tượng JSON có hai trường `{error, field}`, trong đó `field` là tên khóa JSON liên quan (hoặc chuỗi rỗng khi lỗi không gắn với một trường cụ thể).

## Điều kiện tiên quyết

- ViScript `v0.18.0` với các mô-đun thư viện chuẩn `std/http`, `std/json`, `std/map`, `std/str`.
- Nắm mô hình `Result`/`Option`, toán tử `??`, và cách trả về `HttpResp` thông qua `http.json`.

## Mô hình xác thực/quy trình

Quy trình xử lý được tổ chức theo các bước tuần tự, với nguyên tắc "từ chối sớm" (fail-fast) tại điểm phát hiện lỗi:

1. **Định tuyến và đọc thân yêu cầu**: xác định phương thức và đường dẫn; chỉ xử lý `POST /users`.
2. **Kiểm định cú pháp JSON**: giải mã thân yêu cầu bằng `json.decode`. Nếu giải mã thất bại, trả `400` với `field: ""`, không tiếp tục xử lý nghiệp vụ.
3. **Trích xuất trường**: đọc `ten` bằng `json.get_path_str` và `tuoi` bằng `json.get_path_int`, dùng giá trị mặc định (`""`, `0`) khi thiếu để kiểm tra tập trung ở tầng quy tắc.
4. **Kiểm định ngữ nghĩa**: kiểm tra lần lượt tính không rỗng, độ dài tối đa của `ten` (theo số ký tự Unicode, không theo byte), và miền giá trị của `tuoi`. Vi phạm trả `422` cùng tên trường tương ứng.
5. **Chuẩn hóa và phản hồi thành công**: chuẩn hóa `ten` bằng `str.trim`, dựng bản ghi `NguoiDung`, trả `201` với thân JSON có cấu trúc.

Sự phân tách `400` và `422` cho phép máy khách phân biệt lỗi cú pháp (cần sửa định dạng) với lỗi dữ liệu (cần sửa giá trị trường). Trường `field` ổn định theo tên khóa JSON, giúp giao diện người dùng hoặc hệ thống ghi nhật ký ánh xạ lỗi mà không cần phân tích câu thông báo.

## Triển khai

### Mã nguồn `main.vis`

```python
# SPDX-License-Identifier: MIT OR Apache-2.0
use std/http
use std/json
use std/map
use std/str

type Loi derives Json:
    error: str
    field: str

type NguoiDung derives Json:
    ten: str
    tuoi: int

fn loi(status: int, field: str, msg: str) -> map[str, Error]:
    http.json(status, Loi(error: msg, field: field))

fn main():
    let xu_ly = fn(req):
        let m = map.get_or(req, "method", "GET")
        let p = map.get_or(req, "path", "/")
        if p == "/users" and m == "POST":
            let body = map.get_or(req, "body", "")
            let j = match json.decode(body):
                Ok(v): v
                Err(_): return loi(400, "", "body phải là JSON")
            let ten = json.get_path_str(j, "ten") ?? ""
            let tuoi = json.get_path_int(j, "tuoi") ?? 0
            if str.trim(ten) == "":
                return loi(422, "ten", "ten không được rỗng")
            if str.char_count(ten) > 100:
                return loi(422, "ten", "ten tối đa 100 ký tự")
            if tuoi < 1 or tuoi > 150:
                return loi(422, "tuoi", "tuoi phải trong 1..150")
            http.json(201, NguoiDung(ten: str.trim(ten), tuoi: tuoi))
        else:
            loi(404, "", "không thấy tuyến")
    match http.serve("127.0.0.1:18089", xu_ly):
        Ok(_): print("kết thúc")
        Err(e): print("server: " + e.message)
```

### Ghi chú triển khai

- `loi` trả về `HttpResp` (bản ghi phản hồi HTTP `{status, headers, body}` do `http.json` dựng); `http.json` chịu trách nhiệm thiết lập mã trạng thái, header và thân phản hồi.
- `json.decode` được gọi một lần. Khi cú pháp JSON không hợp lệ, hàm trả `Err` và luồng xử lý kết thúc ngay với `400`, tránh mọi xử lý tiếp theo trên dữ liệu không tin cậy.
- Giá trị thiếu được quy về mặc định bằng `??` (`""` cho chuỗi, `0` cho số nguyên), sau đó được kiểm tra bởi các quy tắc miền giá trị; cách này tránh trap khi truy cập trường.
- Chuỗi `ten` được chuẩn hóa bằng `str.trim` trước khi lưu và được kiểm độ dài bằng `str.char_count` (đếm ký tự), phù hợp với dữ liệu tiếng Việt hoặc ký tự ngoài BMP.

## Kiểm thử/kiểm chứng

### Kiểm thử thủ công bằng `curl`

```bash
vis run --no-strict-caps main.vis > /dev/null 2>&1 &
SRV=$!
sleep 1
curl -sS -w '\n' -X POST --data '{"ten":"An","tuoi":20}' http://127.0.0.1:18089/users
# {"ten":"An","tuoi":20}
curl -sS -w '\n' -X POST --data '{"ten":"  ","tuoi":20}' http://127.0.0.1:18089/users
# {"error":"ten không được rỗng","field":"ten"}
curl -sS -w '\n' -X POST --data '{"ten":"An","tuoi":200}' http://127.0.0.1:18089/users
# {"error":"tuoi phải trong 1..150","field":"tuoi"}
curl -sS -w '\n' -X POST --data 'khong-json' http://127.0.0.1:18089/users
# {"error":"body phải là JSON","field":""}
kill $SRV
```

Mã HTTP tương ứng lần lượt là `201`, `422`, `422`, `400`. Giá trị `field: ""` biểu thị lỗi ở mức thân yêu cầu hoặc định tuyến, không gắn với một trường dữ liệu cụ thể.

### Kiểm thử tự động trong shell

```bash
vis run --no-strict-caps main.vis > /dev/null 2>&1 &
SRV=$!
sleep 1
ma() {
  curl -sS -o /tmp/val.json -w '%{http_code}' -X POST --data "$1" http://127.0.0.1:18089/users
}
test "$(ma '{"ten":"An","tuoi":20}')" = 201
test "$(ma '{"ten":"","tuoi":20}')" = 422
grep -q '"field":"ten"' /tmp/val.json
test "$(ma '{"ten":"An","tuoi":0}')" = 422
grep -q '"field":"tuoi"' /tmp/val.json
test "$(ma 'khong-json')" = 400
kill $SRV
```

Kịch bản này kiểm chứng đồng thời mã trạng thái và hình dạng lỗi (`field`) cho các trường hợp hợp lệ, vi phạm ràng buộc trường, và lỗi cú pháp JSON.

## Giới hạn và lưu ý an toàn

- **Kiểu số nguyên**: `json.get_path_int` không nhận giá trị như `20.0` là số nguyên; trường hợp này cho `None`, dẫn đến mặc định `0` và bị từ chối bởi quy tắc miền. Nếu cần chấp nhận, hãy dùng `json.get_path_float` rồi kiểm tra phần thập phân.
- **Trường không khai báo**: ví dụ này bỏ qua khóa lạ trong đối tượng JSON. Nếu yêu cầu nghiêm ngặt, cần kiểm tra tập khóa (ví dụ qua `json.as_map`) trước khi chấp nhận.
- **Thu thập nhiều lỗi**: cách triển khai hiện tại dừng ở lỗi đầu tiên. API thân thiện hơn có thể trả `{errors: [{field, error}, ...]}` bằng cách gom tất cả vi phạm trước khi phản hồi.
- **Không làm lộ chi tiết nội bộ**: không trả trực tiếp thông báo lỗi hạ tầng (ví dụ `UNIQUE constraint failed: users.ten`) cho máy khách; hãy ánh xạ sang thông điệp ổn định như `ten đã tồn tại` kèm mã phù hợp (chẳng hạn `409`) và ghi chi tiết ở phía máy chủ.
- **`Content-Type`**: ví dụ không kiểm tra header `content-type`. Nếu cần, đọc `headers["content-type"]` và trả `415` khi không phải `application/json` (lưu ý khóa header đã được chuẩn hóa chữ thường).
- **Kích thước thân yêu cầu**: runtime giới hạn 8 MiB và trả `413`; không nên đọc hoặc sao chép thêm bản sao thân yêu cầu lớn.
- **Đa ngữ thông báo**: nếu API phục vụ nhiều ngôn ngữ, nên giữ `error` là mã ổn định (ví dụ `E_TEN_RONG`) và dịch ở phía máy khách, hoặc bổ sung cơ chế `lang`/catalog; xem thêm [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md) §7.
- **Thứ tự kiểm định**: ưu tiên cú pháp → kiểu/độ dài → nghiệp vụ → thao tác lưu trữ; không ghi dữ liệu trước khi vượt qua kiểm định.

## Tài liệu liên quan

- [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md) — CRUD API với SQLite và `http.json`.
- [`xu-ly-json.md`](xu-ly-json.md) — `decode`, `get_path_*`, JSON Pointer.
- [`xu-ly-http.md`](xu-ly-http.md) §8 — máy chủ HTTP.
- [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md) §7 — thông điệp đa ngữ.
