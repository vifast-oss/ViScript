<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Gọi API phân trang an toàn trong ViScript

## Mục tiêu

Tài liệu này trình bày một quy trình tham chiếu để truy vấn các API HTTP có phân trang trong ViScript v0.54.0, với các yêu cầu kỹ thuật sau:

- Dừng vòng lặp dựa trên tín hiệu dữ liệu (hết trang), không dựa trên số trang ước lượng trước.
- Áp dụng trần cứng (upper bound) để ngăn vòng lặp vô hạn khi máy chủ phản hồi bất thường.
- Cộng dồn kết quả có kiểm tra kiểu, bỏ qua phần tử không hợp lệ thay vì gây lỗi dừng chương trình.
- Dừng sạch khi một trang gặp lỗi, đồng thời ghi nhận rõ trạng thái chưa hoàn tất.

Ví dụ minh họa sử dụng mô hình phản hồi `{items, next}`, trong đó `next` là URL tuyệt đối của trang kế tiếp hoặc chuỗi rỗng khi đã hết dữ liệu.

## Phạm vi

Tài liệu áp dụng cho các tình huống sau:

- API trả dữ liệu theo trang với cơ chế `page/size`, `offset/limit`, hoặc con trỏ `next`.
- Chương trình khách (client) cần gom toàn bộ kết quả qua nhiều lượt gọi HTTP.
- Dữ liệu trang được biểu diễn dưới dạng JSON và được xử lý bằng `std/http` và `std/json`.

Các biến thể được đề cập ở mức nguyên tắc (không triển khai đầy đủ trong cùng một ví dụ): `next` tương đối, `next` là con trỏ mờ (cursor) không phải URL, và nhu cầu khử trùng phần tử ở biên trang.

Ngoài phạm vi: xác thực/phân quyền, chữ ký yêu cầu, chiến lược lưu trữ con trỏ phân trang bền vững, và các cơ chế phân tán (distributed deduplication, checkpoint đa tiến trình).

## Điều kiện tiên quyết

- Môi trường có ViScript v0.54.0 và lệnh `vis` khả dụng.
- Nắm được cú pháp cơ bản: `use`, `match`, `Result`/`Option`, vòng lặp `while/for`.
- Hiểu cách xử lý lỗi của `std/http` và cách bóc tách JSON bằng `std/json`.
- Ví dụ mạng trong tài liệu chạy với `--no-strict-caps` (phù hợp môi trường thử nghiệm cục bộ). Khi triển khai thực tế, cần cấu hình capability mạng theo chính sách hệ thống.
- Ví dụ gồm hai tiến trình riêng biệt: một tiến trình chạy máy chủ thử, một tiến trình chạy client.

## Mô hình phân trang và quy trình xử lý

### Mô hình dữ liệu

Máy chủ trả về một đối tượng JSON có hai trường:

- `items`: danh sách phần tử của trang hiện tại.
- `next`: vị trí trang kế tiếp. Trong ví dụ chính, đây là URL tuyệt đối; chuỗi rỗng (`""`) biểu thị đã hết trang.

### Quy trình điều khiển

Quy trình lặp được thiết kế theo các bất biến sau:

1. **Điều kiện dừng theo dữ liệu**: chỉ tiếp tục khi `next` khác chuỗi rỗng.
2. **Trần số trang**: giới hạn số lần lặp (trong ví dụ là 10) để bảo vệ trước phản hồi vòng lặp hoặc sinh trang vô hạn.
3. **Kiểm soát kiểu tại biên**: mỗi phần tử trong `items` được chuyển kiểu tường minh (`json.as_int`) trước khi đưa vào tập kết quả.
4. **Thất bại cục bộ theo trang**: nếu một trang lỗi (HTTP/lỗi giải mã/lỗi mạng), quy trình dừng và báo lỗi; kết quả đã gom không được xem là dữ liệu đầy đủ.
5. **Giới hạn thời gian từng trang**: mỗi yêu cầu có timeout để tránh treo toàn bộ tiến trình.

Sơ đồ logic rút gọn:

```text
khởi tạo ds rỗng, tiep = url đầu, so = 0
lặp khi tiep != "" và so < TRẦN:
    gọi HTTP lấy JSON (có timeout)
    nếu Ok:
        đọc items, cộng dồn phần tử hợp kiểu
        đọc next, cập nhật tiep, tăng so
    nếu Err:
        ghi nhận lỗi, đặt tiep = "" để dừng
sau vòng lặp: nếu chạm trần mà vẫn còn next thì cảnh báo
```

## Triển khai tham chiếu

### 1. Máy chủ thử (ba trang)

Máy chủ cục bộ trả về ba trang liên tiếp và kết thúc bằng `next = ""`.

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

Ghi chú triển khai:

- `type Trang derives Json` là cần thiết vì phản hồi chứa hai trường có kiểu khác nhau (`list[int]` và `str`). Điều này giúp `http.json` mã hóa đúng cấu trúc.
- Trường `path` được đọc qua `map.get_or(req, "path", "/")` để có giá trị mặc định an toàn.

### 2. Client gom dồn trang

Client gọi tuần tự từng trang, kiểm tra kiểu phần tử và dừng theo điều kiện đã nêu.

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

Ghi chú triển khai:

- `http.get_json_timeout(tiep, 3000)` giới hạn thời gian chờ mỗi trang ở mức 3000 ms.
- `json.get_path_list(j, "items") ?? []` xử lý trường hợp thiếu trường hoặc sai kiểu bằng cách coi như danh sách rỗng.
- `json.as_int(x)` trả `int?`; phần tử không phải số nguyên sẽ bị bỏ qua, không gây lỗi toàn bộ trang.
- Khi gặp lỗi trang, hàm đặt `tiep = ""` để thoát vòng lặp. Danh sách `ds` có thể mới chỉ chứa dữ liệu một phần; người gọi cần diễn giải kết quả theo ngữ cảnh này.

## Kiểm thử và kiểm chứng

### 1. Chạy thủ công

Lưu máy chủ vào `main.vis` và client vào `client.vis` (chạy ở hai tiến trình).

```bash
vis run --no-strict-caps main.vis > /dev/null 2>&1 &   # server ở cổng 18087
SRV=$!
sleep 1
vis run --no-strict-caps client.vis
# [1, 2, 3, 4, 5]
# 15
kill $SRV
```

Kết quả mong đợi:

- Dòng 1: `[1, 2, 3, 4, 5]`
- Dòng 2: `15`

Quan sát kiểm chứng: vòng lặp dừng tại trang 3 vì `next` là chuỗi rỗng; không có yêu cầu tới trang thứ 4.

### 2. Kiểm thử tự động (kịch bản shell)

```bash
vis run --no-strict-caps main.vis > /dev/null 2>&1 &
SRV=$!
sleep 1
out=$(vis run --no-strict-caps client.vis)
test "$(printf '%s\n' "$out" | sed -n 1p)" = "[1, 2, 3, 4, 5]"
test "$(printf '%s\n' "$out" | sed -n 2p)" = "15"
kill $SRV
```

Kịch bản này xác nhận cả tính đúng của dữ liệu gom dồn và tính dừng của quy trình.

## Giới hạn và lưu ý an toàn

- **`next` là `null`**: `json.get_path_str` trả `None`; biểu thức `?? ""` cho phép dừng đúng. Không nên dùng `json.as_str` trực tiếp khi chưa xác nhận kiểu giá trị.
- **`next` tương đối** (ví dụ `/page/2`): cần ghép bằng `url.join(base, next)` (trả `Result`) trước khi gọi tiếp. Tránh nối chuỗi thủ công vì dễ sai khi `base` có path hoặc query. Lưu ý `url.join` yêu cầu `base` tuyệt đối.
- **`next` trỏ sang host khác**: chỉ theo dõi khi host nằm trong danh sách cho phép. `std/http` chỉ chấp nhận `https`/loopback và cơ chế `cap[Net]` giới hạn host; không nên nới lỏng capability theo giá trị `next` do máy chủ trả về, vì đây là rủi ro SSRF.
- **Máy chủ bỏ qua tham số trang**: cần kiểm tra `next` khác URL vừa gọi. Nếu trùng, nên dừng và báo lỗi để tránh lặp vô ích.
- **Con trỏ mờ (cursor)**: khi `next` là chuỗi mờ (không phải URL), phải giữ nguyên giá trị và gửi lại theo đúng giao thức của API (thường qua query như `?cursor=...`); không suy đoán hay tự phân tích cấu trúc con trỏ.
- **Phân trang kết hợp retry**: có thể retry theo từng trang (xem tài liệu HTTP về retry/backoff), nhưng không retry toàn bộ chuyến từ đầu nếu dữ liệu đã được cộng dồn, vì có nguy cơ nhân đôi bản ghi. Nếu cần an toàn hơn, hãy khử trùng theo khóa ổn định (ví dụ dùng `list.unique` sau khi chuẩn hóa khóa, tùy mô hình dữ liệu).
- **Giới hạn tốc độ (rate limit)**: nếu API yêu cầu, có thể chèn độ trễ giữa các trang bằng `time.sleep_ms` (từ `std/time`). Không sử dụng `sleep` trong ngữ cảnh async.
- **Dữ liệu trùng ở biên trang**: khi dữ liệu nguồn thay đổi trong lúc phân trang, API có thể trả lặp phần tử ở ranh giới. Cần khử trùng theo khóa ổn định nếu bài toán yêu cầu tính duy nhất.
- **Ngữ nghĩa kết quả khi lỗi giữa chừng**: ví dụ hiện trả về danh sách đã gom được; cách này đơn giản nhưng có thể gây hiểu nhầm là dữ liệu đầy đủ. Nếu cần phân biệt rõ "hoàn tất" và "dừng do lỗi", nên đổi kiểu trả về (ví dụ trả cặp `(ds, ok)`).

## Tài liệu liên quan

- [`xu-ly-http.md`](xu-ly-http.md): hướng dẫn `std/http`, `get_json`/`get_json_timeout`, timeout và retry/backoff.
- [`xu-ly-json.md`](xu-ly-json.md): hướng dẫn đọc JSON, `get_path_*`, và các hàm bóc kiểu `as_*`.
- [`xu-ly-url-va-tcp.md`](xu-ly-url-va-tcp.md): hướng dẫn xử lý URL, trong đó có `url.join`.
- [`thu-vien-chuan.md`](thu-vien-chuan.md): tổng quan thư viện chuẩn ViScript (bao gồm `std/list`, `std/time`).
