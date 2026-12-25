<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: ghi nhật ký có cấu trúc

## Mục tiêu

Tài liệu này trình bày cách ghi nhật ký có cấu trúc trong ViScript bằng mô-đun `std/log`. Mục tiêu là chuẩn hóa việc phát sinh sự kiện vận hành theo mô hình "một dòng cho một sự kiện", trong đó mỗi bản ghi có mức độ nghiêm trọng, thông điệp và các trường ngữ cảnh có thể đọc bằng máy. Cách tiếp cận này giúp việc quan sát, lọc và truy vấn log (ví dụ bằng `jq`) trở nên ổn định, đồng thời giảm rủi ro làm hỏng luồng dữ liệu đầu ra của chương trình.

## Phạm vi

- Tài liệu tập trung vào API `std/log`, cấu hình mức/định dạng log qua biến môi trường, và mẫu bổ sung ngữ cảnh như thời điểm UTC và `request_id`.
- Các ví dụ minh họa ghi log ra **stderr** và tách dữ liệu nghiệp vụ ra **stdout**.
- Tài liệu không bao gồm hệ thống thu thập log phân tán, kho lưu trữ log tập trung, truy vết phân tán (distributed tracing), hay cơ chế xoay vòng log tích hợp trong tiến trình.

## Điều kiện tiên quyết

- ViScript `v0.32.0`.
- Các mô-đun chuẩn được sử dụng trong ví dụ: `std/log`, `std/time`, `std/rand`, `std/map`.
- Môi trường shell có thể đặt biến môi trường (`VIS_LOG_LEVEL`, `VIS_LOG_FORMAT`) và công cụ `jq` nếu cần truy vấn log JSON.

## Mô hình log/quy trình

### 1. Mô hình sự kiện và kênh đầu ra

`std/log` ghi nhật ký theo mô hình sự kiện: mỗi lần gọi API tạo một bản ghi tương ứng một sự kiện. Bản ghi được ghi ra **stderr**; **stdout** được dành cho dữ liệu đầu ra của chương trình (để phục vụ pipe hoặc xử lý tiếp bằng công cụ như `jq`). Thiết kế này tách biệt "dữ liệu" và "chẩn đoán", tránh làm hỏng định dạng dữ liệu khi chương trình được nối chuỗi trong pipeline.

Mô-đun không tự động gắn timestamp vào bản ghi. Nếu cần tương quan theo thời gian, chương trình phải tự đưa trường thời điểm vào ngữ cảnh.

### 2. Mức độ log và quy tắc lọc

Bốn mức độ được hỗ trợ: `debug`, `info`, `warn`, `error`. Ngoài ra có thể tắt hoàn toàn bằng mức `off` thông qua cấu hình môi trường.

- Mặc định mức lọc là `info`; các sự kiện `debug` bị ẩn.
- Biến môi trường `VIS_LOG_LEVEL` điều khiển mức lọc: `debug|info|warn|error|off`.
- Giá trị `off` chỉ dùng cho cấu hình lọc (`VIS_LOG_LEVEL`), không dùng làm mức khi phát sinh log.

### 3. Định dạng bản ghi

`VIS_LOG_FORMAT` điều khiển định dạng đầu ra:

- `text` (mặc định): dạng `[info] thông điệp k=v a=b`. Các khóa trường được sắp xếp theo tên để kết quả ổn định.
- `json`: mỗi sự kiện là **một dòng** JSON có dạng `{"level":"info","msg":"…","fields":{…}}`.

Cả hai định dạng đều ghi ra stderr. Khi dùng định dạng JSON, mỗi dòng là một đối tượng JSON độc lập; trường `fields` luôn tồn tại (là object rỗng nếu không có trường bổ sung).

### 4. Quy trình ghi log có ngữ cảnh

Quy trình khuyến nghị cho một sự kiện nghiệp vụ:

1. Xác định mức độ phù hợp (`debug` cho chẩn đoán chi tiết, `info` cho tiến trình bình thường, `warn` cho dấu hiệu bất thường, `error` cho thất bại).
2. Tạo thông điệp ngắn gọn, ổn định, mô tả sự kiện.
3. Đính kèm trường ngữ cảnh có giá trị truy vấn (ví dụ `id`, `status`, `request_id`, `luc`).
4. Gọi `log.with_fields(...)` hoặc API mức cố định (`log.info(...)`, ...).
5. Xử lý `Result[(), Error]` theo ngữ cảnh: ở vị trí câu lệnh có thể bỏ qua; ở đường xử lý quan trọng nên `match` để quyết định phản ứng.
6. Khi ghi log thất bại, dùng kênh dự phòng (`print` hoặc `io.eprintln`) và **không** gọi lại `log.*` để tránh vòng lặp lỗi.

## Triển khai

### 1. Ghi log cơ bản với bốn mức và trường ngữ cảnh

`log.debug`, `log.info`, `log.warn`, `log.error` nhận thông điệp chuỗi. `log.with_fields(mức, thông_điệp, map_trường)` nhận thêm map ngữ cảnh kiểu `map[str, str]`. Tất cả hàm trả về `Result[(), Error]`.

```python
use std/log

fn main():
    log.debug("ẩn mặc định")
    log.info("bắt đầu")
    log.warn("sắp hết hạn")
    log.error("thất bại")
    log.with_fields("info", "đơn hàng", {"id": "A1", "so_luong": "3"})
    print("xong")
```

Chạy và quan sát stderr:

```bash
vis run --no-strict-caps main.vis 2>/tmp/log.txt
cat /tmp/log.txt
# [info] bắt đầu
# [warn] sắp hết hạn
# [error] thất bại
# [info] đơn hàng id=A1 so_luong=3
```

Chuyển sang định dạng JSON (một dòng cho mỗi sự kiện):

```bash
VIS_LOG_FORMAT=json vis run --no-strict-caps main.vis 2>/tmp/log.jsonl
```

Khi lời gọi `log.*` được đặt ở vị trí câu lệnh, giá trị trả về có thể bị bỏ qua. Nếu cần dừng chương trình khi ghi log thất bại, nên `match` kết quả và trả mã thoát phù hợp.

### 2. Bổ sung thời điểm UTC và `request_id`

Vì `std/log` không tự gắn thời gian, có thể bọc một hàm tiện ích để chuẩn hóa trường ngữ cảnh. `with_fields` nhận `map[str, str]`, do đó mọi giá trị cần được biểu diễn dưới dạng chuỗi.

```python
use std/log
use std/map
use std/rand
use std/time

fn luc() -> str:
    match time.format_utc(time.now_ms()):
        Ok(s): s
        Err(_): "?"

fn thong_diep(msg: str, fields: map[str, str]):
    var f = map.insert(fields, "luc", luc())
    f = map.insert(f, "request_id", rand.uuid())
    match log.with_fields("info", msg, f):
        Ok(_): ()
        Err(e): print("log loi: " + e.message)

fn main():
    thong_diep("gọi API", {"url": "https://example.com", "status": "200"})
```

Ghi chú triển khai:

- `rand.uuid()` sinh định danh mới cho mỗi lần gọi. Nếu cần cùng một `request_id` cho toàn bộ vòng đời của một request, hãy sinh một lần ở đầu handler rồi truyền vào các hàm con.
- `time.format_utc(...)` trả `Result`; trong đường log nên có phương án dự phòng (ví dụ `"?"`) thay vì làm gián đoạn luồng xử lý.
- Khi ghi log thất bại, không gọi lại `log` để báo lỗi; dùng `print` hoặc `io.eprintln` làm kênh dự phòng.

### 3. Truy vấn log JSON bằng `jq`

Với `VIS_LOG_FORMAT=json`, mỗi dòng là một đối tượng JSON độc lập, phù hợp để lọc bằng `jq`:

```bash
VIS_LOG_FORMAT=json vis run --no-strict-caps main.vis 2>&1 >/dev/null | tail -3
VIS_LOG_FORMAT=json vis run --no-strict-caps main.vis 2>&1 >/dev/null \
  | jq -r 'select(.level=="warn") | "\(.fields.luc) \(.msg)"'
VIS_LOG_FORMAT=json vis run --no-strict-caps main.vis 2>&1 >/dev/null \
  | jq -r '.fields | to_entries[] | "\(.key)=\(.value)"'
```

Trường `msg` có thể chứa ký tự đặc biệt; bộ mã hóa JSON sẽ tự thoát chuỗi. Trường `fields` luôn là object (có thể rỗng).

### 4. Vận hành trong job/service

- **systemd**: log được journal thu thập; có thể xem bằng `journalctl --user -u <unit> -f` và lọc theo mức bằng `-p warning`.
- **cron**: chuyển stderr vào tệp, ví dụ `>> job.log 2>&1`; nên duy trì quy ước một dòng cho một lượt chạy để tiện lọc bằng `grep`/`awk`.
- **Xoay vòng log**: nên giao cho `logrotate` hoặc journald; chương trình không nên tự cắt tệp log khi đang ghi vì có thể làm mất hoặc hỏng dòng.
- **Mã thoát**: khi xảy ra lỗi nghiệp vụ nghiêm trọng, ghi log rồi thoát với mã khác 0 (ví dụ `proc.exit(1)`); tránh nuốt lỗi và vẫn trả về mã thoát 0.

## Kiểm thử/kiểm chứng

Có thể kiểm chứng hành vi lọc mức và định dạng bằng các lệnh shell. Các kiểm thử dưới đây xác nhận rằng: (i) mức `off` không phát sinh bản ghi, (ii) mức `warn` chỉ giữ sự kiện cảnh báo trở lên, và (iii) định dạng JSON tạo ra dòng có thể truy vấn bằng `jq`.

```bash
VIS_LOG_LEVEL=off vis run --no-strict-caps main.vis 2>/tmp/e.txt
test ! -s /tmp/e.txt

VIS_LOG_LEVEL=warn vis run --no-strict-caps main.vis 2>/tmp/e.txt
grep -q '^\[warn\]' /tmp/e.txt
! grep -q '^\[info\]' /tmp/e.txt

VIS_LOG_FORMAT=json vis run --no-strict-caps main.vis 2>/tmp/e.jsonl
jq -e 'select(.level=="error")' /tmp/e.jsonl >/dev/null
```

Khuyến nghị kiểm thử bổ sung:

- Kiểm tra tính ổn định định dạng khi trường chứa khoảng trắng/ký tự đặc biệt.
- Kiểm tra trường hợp thông điệp có ký tự xuống dòng (`\n`, `\r`) đã được làm sạch trước khi log.
- Kiểm tra rằng các bài test tự động đặt `VIS_LOG_LEVEL=off` khi không cần khẳng định nội dung log, nhằm tránh nhiễu stderr.

## Giới hạn và lưu ý an toàn

- **Tách kênh dữ liệu/chẩn đoán**: không ghi log nghiệp vụ ra stdout. `log.*` đã ghi stderr; tránh dùng `print` thay cho log ở luồng bình thường.
- **Không có timestamp tự động**: nếu cần mốc thời gian, tự thêm trường (ví dụ `luc`) như trong phần triển khai. Không phụ thuộc vào thời điểm hệ điều hành gắn bên ngoài, vì không phải mọi môi trường thu thập đều bảo toàn theo cùng cách.
- **Nguy cơ log injection / phá vỡ cấu trúc dòng**: thông điệp hoặc giá trị trường chứa `\n` hoặc `\r` có thể phá giả định "một dòng một sự kiện". Cần làm sạch trước khi ghi, ví dụ `str.replace(msg, "\n", "\\n")` (và tương tự cho `\r`).
- **Dữ liệu nhạy cảm (PII/secret)**: không ghi token, cookie, mật khẩu, hoặc toàn bộ payload nhạy cảm. Chỉ ghi định danh, mã trạng thái, độ dài, hoặc thông tin đã được khử nhạy cảm. `with_fields` nhận chuỗi nên cần chủ động kiểm soát nội dung được đưa vào.
- **Ràng buộc kiểu của trường**: `with_fields` yêu cầu `map[str, str]`; cần chuyển đổi giá trị không phải chuỗi (ví dụ qua `str(x)` hoặc hàm định dạng thời gian) trước khi đưa vào map.
- **Ổn định trong kiểm thử**: nếu bài test không xác minh log, đặt `VIS_LOG_LEVEL=off` để tránh stderr làm nhiễu kết quả.
- **Lỗi trong chính thao tác log**: khi `log.*` trả về lỗi, không đệ quy gọi `log.error` để báo lại. Hãy dùng kênh dự phòng (`print`/`io.eprintln`).
- **Thứ tự khóa trường**: định dạng text sắp khóa theo tên để ổn định khi so sánh theo byte; không nên phụ thuộc vào thứ tự chèn ban đầu trong map.

## Tài liệu liên quan

- [`xu-ly-cli-va-moi-truong.md`](xu-ly-cli-va-moi-truong.md) §5
- [`huong-dan-chay-dinh-ky.md`](huong-dan-chay-dinh-ky.md)
- [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md)
