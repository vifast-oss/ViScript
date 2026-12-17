<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Kiểm định dữ liệu JSON đầu vào cho API

## Mục tiêu

Tài liệu này mô tả cách kiểm định (validate) JSON đầu vào trước khi xử lý/ghi dữ liệu, đồng thời trả lỗi có cấu trúc để máy khách xử lý được (`{error, field}`).

## Phạm vi

- Áp dụng cho API `POST /users` với kiểm tra tối thiểu: `ten` không rỗng và có độ dài ≤ 100 ký tự; `tuoi` nằm trong khoảng `1..150`.
- Quy ước mã trạng thái: `400` (JSON không hợp lệ), `422` (JSON hợp lệ nhưng vi phạm quy tắc ngữ nghĩa), `201` (hợp lệ).

## Điều kiện tiên quyết

- ViScript `v0.8.0` với `std/http`, `std/json`, `std/map`, `std/str`.
- Đã nắm mô hình `Result/Option` và cách trả `HttpResp`.

## Tài liệu liên quan

[`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md), [`xu-ly-json.md`](xu-ly-json.md), [`xu-ly-http.md`](xu-ly-http.md) §8.

Liên quan: [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md) (CRUD + `http.json`),
[`xu-ly-json.md`](xu-ly-json.md) (`get_path_*`, `decode`), [`xu-ly-http.md`](xu-ly-http.md) §8
(server), [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md) §7 (thông điệp đa ngữ).

## 1. `main.vis`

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

`loi` trả `map[str, Error]` vì `HttpResp` hạ thành map `{status, headers, body}`; `http.json` đã
đặt status/header/body đúng.

## 2. Chạy thử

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

Mã HTTP tương ứng: `201`, `422`, `422`, `400`. `field: ""` nghĩa là lỗi ở mức **body/tuyến**, không
gắn với một trường cụ thể.

## 3. Vì sao đúng

- **Parse một lần**: `json.decode` trả `Err` cho JSON hỏng ⇒ `400`; không bao giờ chạm DB.
- **`422` khác `400`**: body đúng cú pháp nhưng vi phạm quy tắc nghiệp vụ; client biết sửa `field`
  nào thay vì thử lại mù.
- **`field` ổn định**: dùng đúng tên khoá JSON (`ten`, `tuoi`); UI/log có thể ánh xạ mà không parse
  câu thông điệp.
- **Kiểm sau `??`**: `get_path_str` thiếu ⇒ `""`; `get_path_int` thiếu ⇒ `0`; sau đó các kiểm
  rỗng/miền bắt được, không trap.
- **Trim trước khi lưu** và kiểm độ dài **theo ký tự** (`str.char_count`), không theo byte — tên
  tiếng Việt/emoji không bị cắt oan.
- **Trả đúng kiểu**: `NguoiDung` record + `http.json` bảo đảm body JSON và `Content-Type`; không ghép
  chuỗi JSON bằng tay.

## 4. Bẫy

- **`get_path_int` với số thực**: JSON `20.0` không phải `int` ⇒ `None` ⇒ `0` ⇒ báo `tuoi`; nếu
  muốn chấp nhận, dùng `get_path_float` rồi kiểm phần thập phân.
- **Trường lạ**: ví dụ **bỏ qua** khoá không khai báo; nếu cần từ chối, kiểm tập khoá của
  `json.as_map` trước.
- **Thu thập nhiều lỗi**: ví dụ dừng ở lỗi đầu; API thân thiện hơn có thể trả
  `{errors: [{field, error}, …]}` — đổi record thành list, kiểm **tất cả** trường rồi mới trả.
- **Không lộ chi tiết nội bộ**: câu như `UNIQUE constraint failed: users.ten` lộ schema; dịch thành
  `ten đã tồn tại` + `409`, log chi tiết phía server.
- **Content-Type**: ví dụ không kiểm; nếu cần, đọc `headers["content-type"]` và trả `415` khi không
  phải `application/json` (nhớ header đã hạ chữ thường).
- **Body quá lớn**: runtime chặn 8 MiB (`413`); đừng đọc/parse thêm bản sao.
- **Thông điệp đa ngữ**: nếu API phục vụ nhiều ngôn ngữ, giữ `error` là **mã** (`E_TEN_RONG`) và
  dịch ở client, hoặc thêm `lang` + catalog — xem [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md) §7.
- **Thứ tự kiểm**: kiểm cú pháp → kiểu/độ dài → nghiệp vụ → DB; đừng ghi trước rồi mới validate.

## 5. Kiểm thử tự động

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

## 6. Bài tập

1. Trả **tất cả** lỗi trường trong một lần (`errors: list[LoiTruong]`).
2. Thêm `415` khi `content-type` không phải JSON; thêm `409` khi `ten` trùng.
3. Đổi `tuoi` sang ngày sinh `YYYY-MM-DD` và dùng `time.parse_utc`.
4. Thêm `lang` query + catalog `error` vi/en/ja, giữ `field` không đổi.
