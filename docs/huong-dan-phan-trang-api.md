<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Gọi API phân trang an toàn

API thường trả dữ liệu theo trang: page/size, offset/limit, hoặc con trỏ `next`. Bài này viết
vòng lặp **dừng đúng** (hết `next`), **có trần** (không lặp vô hạn khi server lỗi), cộng dồn
đúng kiểu và dừng sạch khi một trang lỗi. Ví dụ dùng API trả `{items, next}` với `next` là URL
tuyệt đối; phần cuối nêu biến thể con trỏ.

Liên quan: [`xu-ly-http.md`](xu-ly-http.md) (get_json/timeout/retry), [`xu-ly-json.md`](xu-ly-json.md)
(`get_path_*`, `as_*`), [`xu-ly-url-va-tcp.md`](xu-ly-url-va-tcp.md) (`url.join`),
[`xu-ly-http.md`](xu-ly-http.md) §6.1 (retry/backoff).

## 1. Server thử (ba trang)

```python
use std/http
use std/map

type Trang derives Json:
    items: list[int]
    next: str

fn main():
    let xu_ly = fn(req):
        let p = map.get_or(req, "path", "/")
        if p == "/page/1":
            http.json(200, Trang(items: [1, 2], next: "http://127.0.0.1:18087/page/2"))
        elif p == "/page/2":
            http.json(200, Trang(items: [3], next: "http://127.0.0.1:18087/page/3"))
        elif p == "/page/3":
            http.json(200, Trang(items: [4, 5], next: ""))
        else:
            http.json(404, {"loi": "khong thay"})
    match http.serve("127.0.0.1:18087", xu_ly):
        Ok(_): ()
        Err(e): print(e.message)
```

`type Trang derives Json` bắt buộc: `{"items": [...], "next": "..."}` có hai kiểu khác nhau nên
không viết được bằng map literal của ViScript (`http.json` sẽ báo kiểu).

## 2. Client

```python
use std/http
use std/json

fn lay_tat_ca(url: str) -> list[int]:
    var ds: list[int] = []
    var tiep = url
    var so = 0
    while tiep != "" and so < 10:
        match http.get_json_timeout(tiep, 3000):
            Ok(j):
                let xs = json.get_path_list(j, "items") ?? []
                for x in xs:
                    match json.as_int(x):
                        Some(n): ds = ds.push(n)
                        None: ()
                tiep = json.get_path_str(j, "next") ?? ""
                so = so + 1
            Err(e):
                print("dừng ở trang " + str(so + 1) + ": " + e.message)
                tiep = ""
    if so >= 10 and tiep != "":
        print("cảnh báo: chạm trần 10 trang, còn dữ liệu")
    ds

fn main():
    let ds = lay_tat_ca("http://127.0.0.1:18087/page/1")
    print(ds)
    print(ds.sum())
```

## 3. Chạy thử

Lưu server vào `main.vis`, client vào `client.vis` (hai tiến trình).

```bash
vis run --no-strict-caps main.vis > /dev/null 2>&1 &   # server ở cổng 18087
SRV=$!
sleep 1
vis run --no-strict-caps client.vis
# [1, 2, 3, 4, 5]
# 15
kill $SRV
```

Dừng đúng ở trang 3 vì `next = ""`; không đọc trang 4 (404).

## 4. Vì sao đúng

- **Điều kiện dừng là dữ liệu**, không phải số trang đoán trước: `tiep != ""`.
- **Trần cứng 10 trang**: server trả `next` trỏ lại trang cũ hoặc sinh vô hạn thì vòng lặp vẫn
  dừng và in cảnh báo — không treo CI.
- **Cộng dồn có kiểm kiểu**: `get_path_list` trả `list[Json]?`; `json.as_int` trả `int?`; phần tử
  lạ bị bỏ qua thay vì trap.
- **Lỗi một trang dừng cả chuyến** và in lý do; `ds` đang có **không** bị trả về như dữ liệu đầy
  đủ — người gọi biết lần chạy không trọn (muốn partial thì đổi kiểu trả, xem bài tập 3).
- **`timeout` từng trang** 3 s: một trang treo không kéo cả job.

## 5. Bẫy

- **`next: null`** (JSON null) ⇒ `get_path_str` trả `None`, `?? ""` dừng đúng; đừng dùng
  `as_str` trực tiếp trên `Json` nếu chưa chắc kiểu.
- **`next` tương đối** (`/page/2`): ghép bằng `url.join(base, next)` (trả `Result`) trước khi gọi;
  đừng nối chuỗi tay — sai khi base có path/query.
- **`next` trỏ host khác**: chỉ theo nếu host nằm trong danh sách cho phép. `std.http` chỉ cho
  `https`/loopback và `cap[Net]` chặn host, nhưng đừng tự mở rộng cap theo `next` do server trả —
  đó là đường SSRF.
- **Server bỏ qua tham số trang**: luôn kiểm `next` **khác** URL vừa gọi; nếu bằng, dừng và báo
  lỗi thay vì lặp.
- **API con trỏ (cursor)**: `next` có thể là chuỗi mờ, không phải URL; giữ nguyên giá trị và gửi
  lại qua query (`?cursor=...`) — đừng parse/đoán nội dung.
- **Phân trang + retry**: retry từng trang theo `xu-ly-http.md` §6.1, nhưng **không** retry cả
  chuyến từ đầu nếu đã cộng dồn — dễ nhân đôi; hoặc gom theo id rồi `unique`.
- **Rate limit**: chèn `time.sleep_ms` giữa các trang nếu API yêu cầu; đừng sleep trong async.
- **Dữ liệu trùng giữa trang**: API có thể trả lại phần tử ở biên khi dữ liệu đổi; dedupe bằng
  khoá ổn định nếu bài toán cần.

## 6. Kiểm thử tự động

```bash
vis run --no-strict-caps main.vis > /dev/null 2>&1 &
SRV=$!
sleep 1
out=$(vis run --no-strict-caps client.vis)
test "$(printf '%s\n' "$out" | sed -n 1p)" = "[1, 2, 3, 4, 5]"
test "$(printf '%s\n' "$out" | sed -n 2p)" = "15"
kill $SRV
```

## 7. Bài tập

1. Đổi server trả `next` tương đối; dùng `url.join` trong client.
2. Thêm retry 2 lần mỗi trang khi gặp 502/503 (dùng `get_resp_timeout`).
3. Trả `(ds, ok)` để phân biệt "hết trang" và "dừng vì lỗi giữa chừng".
4. Dedupe theo id khi API có thể trả trùng phần tử ở biên trang.
