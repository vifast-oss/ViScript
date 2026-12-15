<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Xác thực webhook bằng HMAC-SHA256

Webhook công khai ai cũng gọi được, nên phải **xác thực** trước khi xử lý: chữ ký HMAC trên
timestamp + body thô, so sánh **hằng thời gian**, cửa sổ thời gian chống phát lại. Bài này dựng
`POST /hook` trả `401` khi thiếu/sai chữ ký hoặc timestamp cũ, `200` khi hợp lệ.

Liên quan: [`xu-ly-bao-mat.md`](xu-ly-bao-mat.md) §6 (secret, `ct_eq`), [`xu-ly-http.md`](xu-ly-http.md)
§8 (server), [`huong-dan-webhook.md`](huong-dan-webhook.md) (JSON), [`xu-ly-rand-va-bam.md`](xu-ly-rand-va-bam.md)
(HMAC/SHA), [`huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md) (chống xử lý trùng).

## 1. Giao thức

Mỗi request có hai header:

| Header | Nội dung |
|---|---|
| `X-Timestamp` | epoch **giây** (UTC), ví dụ `1797120000` |
| `X-Signature` | hex **HMAC-SHA256(secret, timestamp + "." + body_thô)** |

Server kiểm: đủ header → timestamp lệch ≤ **300 s** → chữ ký khớp (so sánh hằng thời gian).
Sai bất kỳ bước nào trả `401`, **không** tiết lộ bước nào sai.

## 2. `main.vis`

```python
# SPDX-License-Identifier: MIT OR Apache-2.0
use std/crypto
use std/env
use std/http
use std/json
use std/map
use std/str
use std/time

type Loi derives Json:
    error: str

fn main():
    let secret = match env.require("WEBHOOK_SECRET"):
        Ok(s): s
        Err(e):
            print("thiếu WEBHOOK_SECRET: " + e.message)
            return
    let xu_ly = fn(req):
        let hs = map.get_or(req, "headers", {})
        let sig = map.get_or(hs, "x-signature", "")
        let ts = map.get_or(hs, "x-timestamp", "")
        let body = map.get_or(req, "body", "")
        if sig == "" or ts == "":
            return http.json(401, Loi(error: "không xác thực được"))
        let tsn = str.parse_int(ts) ?? 0
        let now = time.now_ms() // 1000
        let lech = if now > tsn: now - tsn else: tsn - now
        if lech > 300:
            return http.json(401, Loi(error: "không xác thực được"))
        let mac = crypto.hmac_sha256(secret, ts + "." + body)
        if not crypto.ct_eq(mac, sig):
            return http.json(401, Loi(error: "không xác thực được"))
        http.json(200, {"ok": true})
    match http.serve("127.0.0.1:18088", xu_ly):
        Ok(_): print("kết thúc")
        Err(e): print("server: " + e.message)
```

## 3. Chạy thử

```bash
WEBHOOK_SECRET=abc vis run --no-strict-caps main.vis > /dev/null 2>&1 &
SRV=$!
sleep 1
TS=$(date +%s)
BODY='{"a":1}'
SIG=$(TS="$TS" BODY="$BODY" python3 -c 'import hmac,hashlib,os;print(hmac.new(b"abc",(os.environ["TS"]+"."+os.environ["BODY"]).encode(),hashlib.sha256).hexdigest())')
curl -sS -o /dev/null -w '%{http_code}\n' -X POST \
  -H "X-Timestamp: $TS" -H "X-Signature: $SIG" --data "$BODY" \
  http://127.0.0.1:18088/hook
# 200
curl -sS -o /dev/null -w '%{http_code}\n' -X POST \
  -H "X-Timestamp: $TS" -H "X-Signature: deadbeef" --data "$BODY" \
  http://127.0.0.1:18088/hook
# 401
curl -sS -o /dev/null -w '%{http_code}\n' -X POST \
  -H "X-Timestamp: 1" -H "X-Signature: $SIG" --data "$BODY" \
  http://127.0.0.1:18088/hook
# 401
curl -sS -o /dev/null -w '%{http_code}\n' -X POST --data "$BODY" \
  http://127.0.0.1:18088/hook
# 401
kill $SRV
```

Bên gửi (Python) tính chữ ký trên đúng chuỗi `timestamp + "." + body`; đổi một byte trong body
là chữ ký sai.

## 4. Vì sao đúng

- **Ký trên body thô**: server dùng `req["body"]` **nguyên văn**; nếu bên gửi ký JSON rồi
  serialize lại (thêm khoảng trắng, đổi thứ tự khoá), chữ ký sẽ khác — thống nhất "ký đúng byte
  sẽ gửi".
- **`crypto.ct_eq`** so sánh hằng thời gian, không rò rỉ vị trí sai qua thời gian; `==` trên
  chuỗi hex cũng rò rỉ tương tự nhưng `ct_eq` là hợp đồng rõ ràng.
- **Timestamp trong HMAC**: chữ ký gắn với thời điểm, nên chặn được việc sửa `X-Timestamp` để mở
  rộng cửa sổ.
- **Cửa sổ 300 s**: đủ cho lệch NTP thông thường; cũ hơn ⇒ `401`, không xử lý.
- **`env.require`**: thiếu secret là lỗi cấu hình, dừng ngay thay vì chạy với secret rỗng.
- **Không tiết lộ lý do**: mọi nhánh trả cùng `401` + cùng câu `không xác thực được`; chi tiết
  (thiếu header/timestamp lệch/chữ ký sai) chỉ ghi log phía server nếu cần, đừng trả cho client.

## 5. Bẫy

- **Proxy/khung viết lại body** (nén, đổi charset, thêm newline) làm hỏng chữ ký; đọc body thô
  trước khi parse, và cấu hình proxy giữ nguyên.
- **Ký chuỗi đã decode rồi encode lại**: `json.encode(json.decode(body))` thường **khác byte** với
  body gốc — không dùng để kiểm chữ ký.
- **Lệch đồng hồ**: máy chủ không NTP có thể lệch vài phút; cửa sổ 300 s là thoả hiệp, đừng nới
  thành 1 ngày.
- **Phát lại trong cửa sổ**: timestamp còn hạn thì request cũ vẫn hợp lệ; cần chống trùng thì
  thêm id sự kiện + bảng dedupe ([`huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md)).
- **Xoay secret**: chấp nhận **hai** secret trong thời gian chuyển (thử secret mới trước, rồi cũ),
  đừng đổi đột ngột làm rơi request.
- **So sánh sai kiểu**: `hmac_sha256` trả hex **chữ thường**; header gửi hex **chữ hoa** sẽ không
  khớp nếu không hạ chữ thường trước khi so.
- **Log**: không log `secret`, chữ ký đầy đủ hay body chứa PII; chỉ log mã trạng thái + id sự kiện.
- **Giới hạn body**: runtime đã chặn 8 MiB; đừng đọc/ghi thêm bản sao khổng lồ trước khi kiểm.

## 6. Kiểm thử tự động

```bash
WEBHOOK_SECRET=abc vis run --no-strict-caps main.vis > /dev/null 2>&1 &
SRV=$!
sleep 1
TS=$(date +%s); BODY='{"a":1}'
SIG=$(TS="$TS" BODY="$BODY" python3 -c 'import hmac,hashlib,os;print(hmac.new(b"abc",(os.environ["TS"]+"."+os.environ["BODY"]).encode(),hashlib.sha256).hexdigest())')
ma() {
  curl -sS -o /dev/null -w '%{http_code}' -X POST "$@"
}
test "$(ma -H "X-Timestamp: $TS" -H "X-Signature: $SIG" --data "$BODY" http://127.0.0.1:18088/hook)" = 200
test "$(ma -H "X-Timestamp: $TS" -H "X-Signature: 00" --data "$BODY" http://127.0.0.1:18088/hook)" = 401
test "$(ma -H "X-Timestamp: 1" -H "X-Signature: $SIG" --data "$BODY" http://127.0.0.1:18088/hook)" = 401
test "$(ma --data "$BODY" http://127.0.0.1:18088/hook)" = 401
kill $SRV
```

## 7. Bài tập

1. Đổi sang HMAC-SHA512 (hex 128 ký tự) và cập nhật bên gửi.
2. Hỗ trợ xoay secret: thử `WEBHOOK_SECRET_NEW` trước, rồi `WEBHOOK_SECRET`.
3. Thêm header `X-Event-Id` + bảng dedupe để chặn phát lại trong cửa sổ 300 s.
4. Trả `400` khi body không phải JSON **sau khi** đã xác thực (không tiết lộ trước).
