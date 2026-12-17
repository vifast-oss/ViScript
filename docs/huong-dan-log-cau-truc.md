<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: ghi nhật ký có cấu trúc

## Mục tiêu

Tài liệu này trình bày cách ghi nhật ký có cấu trúc bằng `std/log`: một dòng cho một sự kiện, có mức độ (`debug/info/warn/error`), có trường ngữ cảnh máy đọc được, và có thể truy vấn bằng `jq`.

## Phạm vi

- Nhật ký ghi ra **stderr**; ví dụ tập trung vào `with_fields`, `request_id`, thời điểm.
- Không bao gồm hệ thống thu thập/phân tích log phân tán.

## Điều kiện tiên quyết

- ViScript `v0.8.0`, module `std/log`, `std/time`.

## Tài liệu liên quan

[`xu-ly-cli-va-moi-truong.md`](xu-ly-cli-va-moi-truong.md) §5, [`huong-dan-chay-dinh-ky.md`](huong-dan-chay-dinh-ky.md), [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md).

## 1. Bốn mức và hai định dạng

- Mặc định mức `info`: `debug` bị ẩn; đổi bằng `VIS_LOG_LEVEL=debug|info|warn|error|off`.
- `VIS_LOG_FORMAT=text` (mặc định): `[info] thông điệp k=v a=b`, khoá sắp theo tên.
- `VIS_LOG_FORMAT=json`: **một dòng** `{"level":"info","msg":"…","fields":{…}}`.
- Tất cả ghi **stderr**; stdout dành cho dữ liệu (để pipe/`jq`). Không có timestamp tự động.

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

```bash
vis run --no-strict-caps main.vis 2>/tmp/log.txt
cat /tmp/log.txt
# [info] bắt đầu
# [warn] sắp hết hạn
# [error] thất bại
# [info] đơn hàng id=A1 so_luong=3
VIS_LOG_FORMAT=json vis run --no-strict-caps main.vis 2>/tmp/log.jsonl
```

`log.*` trả `Result[(), Error]`; khi ghi ở **vị trí câu lệnh** thì bỏ qua giá trị. Muốn dừng khi
log lỗi thì `match` và trả mã thoát.

## 2. Thêm thời điểm và `request_id`

`log.*` không tự thêm thời gian. Bọc một hàm nhỏ để mọi dòng có `luc` (UTC) và `request_id`;
`with_fields` nhận `map[str, str]` nên mọi giá trị phải là chuỗi.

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

- `rand.uuid()` sinh id mỗi lần gọi; muốn **cùng** id cho cả request, sinh một lần ở đầu handler
  rồi truyền vào các hàm.
- `time.format_utc` trả `Result`; rơi về `"?"` thay vì trap trong đường log.
- Nếu `log` lỗi, **không** gọi `log` để báo (vòng lặp); dùng `print`/`io.eprintln` dự phòng.

## 3. Đọc bằng `jq`

```bash
VIS_LOG_FORMAT=json vis run --no-strict-caps main.vis 2>&1 >/dev/null | tail -3
VIS_LOG_FORMAT=json vis run --no-strict-caps main.vis 2>&1 >/dev/null \
  | jq -r 'select(.level=="warn") | "\(.fields.luc) \(.msg)"'
VIS_LOG_FORMAT=json vis run --no-strict-caps main.vis 2>&1 >/dev/null \
  | jq -r '.fields | to_entries[] | "\(.key)=\(.value)"'
```

Mỗi dòng là **một** object JSON; `fields` luôn là object (rỗng nếu không có). `msg` có thể chứa
dấu ngoặc/ký tự đặc biệt — JSON encoder tự thoát.

## 4. Log trong job/service

- **systemd**: log vào journal; xem `journalctl --user -u <unit> -f`, lọc bằng `-p warning`.
- **cron**: chuyển stderr vào tệp `>> job.log 2>&1`; log một dòng/lượt để `grep`/`awk` đọc được.
- **Xoay vòng log**: để `logrotate`/journald lo; chương trình không tự cắt tệp (cắt khi đang ghi
  làm mất dòng).
- **Mã thoát**: log lỗi rồi `proc.exit(1)`; đừng nuốt lỗi để exit 0.

## 5. Bẫy

- **Log ra stdout**: làm hỏng dữ liệu pipe/`jq`; `log.*` đã ghi stderr, đừng `print` thay log.
- **Không có timestamp**: thêm `luc` như §2 nếu cần tương quan; đừng dựa vào giờ hệ điều hành gắn
  sau (journald có nhưng tệp text thì không).
- **Log injection**: `msg` chứa `\n` sẽ phá “một dòng một sự kiện”; sanitize trước:
  `str.replace(msg, "\n", "\\n")` (và `\r`).
- **PII/secret**: không log token, cookie, mật khẩu, toàn bộ body; log id/trạng thái/độ dài.
  `with_fields` là chuỗi — đừng “tiện tay” nhét nguyên request.
- **Giá trị không phải chuỗi**: `with_fields` cần `map[str,str]`; đổi bằng `str(x)` hoặc
  `time.format_*` trước khi đưa vào.
- **Mức log trong test**: test ổn định nên đặt `VIS_LOG_LEVEL=off` nếu không kiểm log, tránh stderr
  lẫn vào assert.
- **Log lỗi của chính log**: báo bằng `print`/`io.eprintln`, không đệ quy `log.error`.
- **Thứ tự khoá**: text sắp khoá theo tên (ổn định để so byte); đừng dựa vào thứ tự chèn.

## 6. Kiểm thử

```bash
VIS_LOG_LEVEL=off vis run --no-strict-caps main.vis 2>/tmp/e.txt
test ! -s /tmp/e.txt
VIS_LOG_LEVEL=warn vis run --no-strict-caps main.vis 2>/tmp/e.txt
grep -q '^\[warn\]' /tmp/e.txt
! grep -q '^\[info\]' /tmp/e.txt
VIS_LOG_FORMAT=json vis run --no-strict-caps main.vis 2>/tmp/e.jsonl
jq -e 'select(.level=="error")' /tmp/e.jsonl >/dev/null
```

## 7. Bài tập

1. Thêm `muc`/`ma` vào `with_fields` và lọc `error` bằng `jq`.
2. Sanitize `\n`/`\r` trong `msg` rồi kiểm mỗi dòng đúng một JSON.
3. Sinh `request_id` một lần trong handler HTTP (guide router) và log cùng id cho mọi bước.
4. Đo chi phí: 10.000 dòng text vs json vào `/dev/null` bằng `time`.
