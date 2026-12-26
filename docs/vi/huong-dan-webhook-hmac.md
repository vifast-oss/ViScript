<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: Xác thực webhook bằng HMAC-SHA256

> Tài liệu này mô tả một cơ chế xác thực webhook tối thiểu nhưng có cơ sở an toàn rõ ràng cho ViScript v0.49.0. Cơ chế dựa trên chữ ký HMAC-SHA256 gắn với dấu thời gian và thân yêu cầu thô, kết hợp so sánh hằng thời gian và cửa sổ chống phát lại.

## Mục tiêu

Tài liệu nhằm hướng dẫn người triển khai:

- Xác thực yêu cầu webhook trước khi xử lý nghiệp vụ, thay vì tin tưởng mọi lời gọi đến điểm cuối công khai.
- Xây dựng chữ ký HMAC-SHA256 trên dữ liệu có tính chuẩn tắc (`timestamp + "." + body_thô`) để ràng buộc chữ ký với cả thời điểm và nội dung.
- Từ chối yêu cầu không hợp lệ bằng phản hồi `401` với thông điệp trung tính, không làm lộ nguyên nhân thất bại cụ thể.
- Giảm rủi ro phát lại (replay) bằng cửa sổ thời gian hữu hạn.

Kết quả kỳ vọng là một điểm cuối `POST /hook` chỉ trả `200` khi yêu cầu đáp ứng đầy đủ điều kiện xác thực; các trường hợp còn lại trả `401`.

## Phạm vi

Tài liệu này áp dụng cho:

- Ứng dụng ViScript v0.49.0 dùng `std/http` để tiếp nhận webhook qua HTTP.
- Mô hình xác thực đối xứng: bên gửi và bên nhận chia sẻ trước một bí mật (`WEBHOOK_SECRET`).
- Kiểm tra tính xác thực và tính toàn vẹn của thân yêu cầu ở mức byte thô, trước khi diễn giải JSON cho nghiệp vụ.

Tài liệu này **không** bao gồm:

- Cơ chế chống xử lý trùng trong cửa sổ hợp lệ (idempotency/dedupe). Vấn đề này được xử lý riêng tại [huong-dan-webhook-idempotency.md](huong-dan-webhook-idempotency.md).
- Phân quyền nghiệp vụ sau khi xác thực, mã hóa kênh truyền, hay quản lý vòng đời bí mật ở quy mô hạ tầng.
- Xác thực bằng chữ ký bất đối xứng (chữ ký số khóa công khai/khóa riêng).

## Điều kiện tiên quyết

Người đọc cần chuẩn bị:

- Bộ công cụ ViScript v0.49.0, chạy được lệnh `vis run`.
- Kiến thức cơ bản về HTTP header, JSON và khái niệm HMAC.
- Một biến môi trường `WEBHOOK_SECRET` chứa bí mật dùng chung giữa bên gửi và bên nhận.
- Đồng hồ hệ thống của máy chủ được đồng bộ tương đối chính xác (khuyến nghị NTP), vì cơ chế có cửa sổ thời gian.
- Công cụ kiểm thử dòng lệnh: `curl` và `python3` (để sinh chữ ký mẫu ở phía gửi).

Các mô-đun thư viện chuẩn được sử dụng: `std/crypto`, `std/env`, `std/http`, `std/json`, `std/map`, `std/str`, `std/time`.

## Mô hình đe doạ và giả định

### Tác nhân đe doạ

Điểm cuối webhook là tài nguyên công khai ở mức mạng: bất kỳ tác nhân nào biết URL đều có thể gửi yêu cầu. Mô hình đe doạ xem xét các hành vi sau:

- **Giả mạo yêu cầu**: kẻ tấn công gửi yêu cầu không có chữ ký hợp lệ.
- **Chỉnh sửa nội dung**: kẻ tấn công thay đổi body hoặc dấu thời gian sau khi yêu cầu hợp lệ được phát hành.
- **Phát lại yêu cầu cũ**: kẻ tấn công thu lại một yêu cầu hợp lệ và gửi lại sau đó.
- **Dò phản hồi**: kẻ tấn công suy luận nguyên nhân thất bại từ thông điệp lỗi hoặc khác biệt thời gian xử lý.

### Giả định

- Bí mật `WEBHOOK_SECRET` chỉ được biết bởi bên gửi và bên nhận, không được nhúng cứng trong mã nguồn, không ghi vào nhật ký.
- Bên gửi và bên nhận thống nhất cùng một quy ước chuẩn tắc: ký trên chuỗi `timestamp + "." + body_thô`, trong đó `body` là đúng chuỗi byte sẽ truyền trên dây.
- Độ lệch đồng hồ giữa hai bên nằm trong giới hạn cửa sổ cho phép (300 giây trong ví dụ này).
- Kênh truyền nên được bảo vệ bằng TLS ở tầng triển khai; HMAC trong tài liệu này bảo vệ tính xác thực/toàn vẹn thông điệp, không thay thế bảo mật kênh truyền.

### Ngoài phạm vi đe doạ

- Bí mật bị lộ hoàn toàn ở phía gửi hoặc phía nhận.
- Tấn công từ chối dịch vụ ở tầng mạng/hạ tầng.
- Phát lại **trong** cửa sổ 300 giây khi nội dung vẫn hợp lệ về chữ ký và thời gian (cần bổ sung cơ chế idempotency).

## Thiết kế xác thực HMAC

### Định dạng giao thức

Mỗi yêu cầu phải mang hai header:

| Header | Giá trị | Ý nghĩa |
|---|---|---|
| `X-Timestamp` | Số nguyên epoch giây (UTC), ví dụ `1797120000` | Thời điểm bên gửi tạo chữ ký |
| `X-Signature` | Chuỗi hex của `HMAC-SHA256(secret, timestamp + "." + body_thô)` | Chữ ký xác thực thông điệp |

Chuỗi đầu vào cho hàm HMAC có dạng chuẩn tắc:

```text
<timestamp> + "." + <body_thô>
```

Trong đó `body_thô` là nội dung thân yêu cầu đúng như được gửi đi, không phải bản đã parse rồi tái tuần tự hóa.

### Quy trình kiểm chứng phía nhận

Máy chủ xử lý theo trình tự sau:

1. Đọc các header `x-signature` và `x-timestamp` cùng `body` thô từ yêu cầu.
2. Từ chối nếu thiếu `X-Signature` hoặc `X-Timestamp`.
3. Phân tích `X-Timestamp` thành số nguyên; lấy thời gian hiện tại bằng `time.now_ms() // 1000` và tính độ lệch tuyệt đối.
4. Từ chối nếu độ lệch vượt quá 300 giây.
5. Tính lại MAC bằng `crypto.hmac_sha256(secret, ts + "." + body)`.
6. So sánh MAC tính được với chữ ký nhận được bằng `crypto.ct_eq` (so sánh hằng thời gian).
7. Chỉ khi mọi bước trên thành công mới tiếp tục xử lý nghiệp vụ và trả `200`.

Mọi nhánh thất bại đều trả cùng phản hồi `401` với thân lỗi trung tính (`{"error":"không xác thực được"}`), nhằm tránh lộ thông tin về bước kiểm tra nào đã thất bại.

### Cơ sở thiết kế

- **Ký trên body thô**: chữ ký gắn với byte thực tế được truyền. Nếu bên gửi ký trên cấu trúc đã parse rồi serialize lại, khác biệt biểu diễn (khoảng trắng, thứ tự khóa, kiểu xuống dòng) sẽ làm lệch chữ ký.
- **Đưa timestamp vào dữ liệu ký**: dấu thời gian trở thành một phần của thông điệp được xác thực; kẻ tấn công không thể sửa `X-Timestamp` để né cửa sổ hết hạn mà không làm hỏng chữ ký.
- **So sánh hằng thời gian (`crypto.ct_eq`)**: giảm nguy cơ rò rỉ thông tin qua sai khác thời gian so sánh. Đây là hợp đồng an toàn rõ ràng hơn so với so sánh chuỗi thông thường.
- **Cửa sổ 300 giây**: dung hòa sai lệch đồng hồ nhỏ (NTP) và hạn chế thời gian phát lại. Yêu cầu quá cũ bị từ chối.
- **Phản hồi lỗi trung tính**: không phân biệt "thiếu header", "hết hạn" hay "sai chữ ký" trong phản hồi cho client; chi tiết chỉ nên ghi ở nhật ký phía máy chủ khi cần.

## Triển khai

### Mã nguồn tham chiếu (`main.vis`)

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

### Ghi chú triển khai

- `env.require("WEBHOOK_SECRET")` buộc cấu hình bí mật phải tồn tại; thiếu bí mật là lỗi cấu hình và chương trình dừng sớm thay vì chạy với giá trị rỗng.
- `map.get_or` được dùng để đọc trường có thể thiếu (`headers`, `x-signature`, `x-timestamp`, `body`) với giá trị mặc định an toàn.
- `str.parse_int(ts) ?? 0` khiến timestamp không phân tích được rơi về giá trị `0`, từ đó độ lệch thời gian sẽ vượt cửa sổ và yêu cầu bị từ chối (thất bại an toàn).
- `crypto.hmac_sha256` trả về chuỗi hex chữ thường; bên gửi phải tạo chữ ký cùng biểu diễn (hoặc chuẩn hóa trước khi so sánh ở phía nhận nếu có quy ước khác).
- Máy chủ lắng nghe tại `127.0.0.1:18088` trong ví dụ; khi triển khai thực tế cần đặt sau hạ tầng mạng phù hợp.

## Kiểm thử và kiểm chứng

### Kiểm thử thủ công bằng `curl`

Chạy máy chủ:

```bash
WEBHOOK_SECRET=abc vis run --no-strict-caps main.vis > /dev/null 2>&1 &
SRV=$!
sleep 1
```

Tạo chữ ký hợp lệ từ phía gửi (cùng bí mật, cùng chuỗi chuẩn tắc):

```bash
TS=$(date +%s)
BODY='{"a":1}'
SIG=$(TS="$TS" BODY="$BODY" python3 -c 'import hmac,hashlib,os;print(hmac.new(b"abc",(os.environ["TS"]+"."+os.environ["BODY"]).encode(),hashlib.sha256).hexdigest())')
```

Các trường hợp kiểm chứng:

```bash
# Trường hợp hợp lệ: chữ ký đúng, timestamp trong cửa sổ
curl -sS -o /dev/null -w '%{http_code}\n' -X POST \
  -H "X-Timestamp: $TS" -H "X-Signature: $SIG" --data "$BODY" \
  http://127.0.0.1:18088/hook
# Kỳ vọng: 200

# Chữ ký sai
curl -sS -o /dev/null -w '%{http_code}\n' -X POST \
  -H "X-Timestamp: $TS" -H "X-Signature: deadbeef" --data "$BODY" \
  http://127.0.0.1:18088/hook
# Kỳ vọng: 401

# Timestamp quá cũ (ngoài cửa sổ 300 giây)
curl -sS -o /dev/null -w '%{http_code}\n' -X POST \
  -H "X-Timestamp: 1" -H "X-Signature: $SIG" --data "$BODY" \
  http://127.0.0.1:18088/hook
# Kỳ vọng: 401

# Thiếu header xác thực
curl -sS -o /dev/null -w '%{http_code}\n' -X POST --data "$BODY" \
  http://127.0.0.1:18088/hook
# Kỳ vọng: 401

kill $SRV
```

Quan sát quan trọng: bên gửi tính chữ ký trên đúng chuỗi `timestamp + "." + body`. Chỉ cần thay đổi một byte trong body, chữ ký sẽ không còn khớp.

### Kiểm thử tự động (kịch bản shell)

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

Kịch bản này xác nhận bốn bất biến tối thiểu: chấp nhận yêu cầu hợp lệ; từ chối chữ ký sai; từ chối timestamp ngoài cửa sổ; từ chối khi thiếu header xác thực.

## Giới hạn và lưu ý an toàn

- **Tính chuẩn tắc của body**: proxy hoặc tầng trung gian có thể nén, đổi charset, thêm ký tự xuống dòng hoặc viết lại body. Cần đảm bảo máy chủ nhận đúng byte gốc và proxy không biến đổi nội dung.
- **Không ký trên dữ liệu tái mã hóa**: biểu diễn như `json.encode(json.decode(body))` thường cho byte khác body gốc (khác khoảng trắng/thứ tự khóa). Không dùng bản tái mã hóa để kiểm chữ ký.
- **Lệch đồng hồ**: máy chủ không đồng bộ NTP có thể lệch vài phút. Cửa sổ 300 giây là một thỏa hiệp thực dụng; không nên nới rộng quá mức (ví dụ một ngày) vì sẽ làm tăng cửa sổ phát lại.
- **Phát lại trong cửa sổ hợp lệ**: một yêu cầu có chữ ký đúng và timestamp còn hạn vẫn có thể bị phát lại trong 300 giây. Cần bổ sung `X-Event-Id` và bảng dedupe nếu nghiệp vụ yêu cầu xử lý đúng một lần (xem [huong-dan-webhook-idempotency.md](huong-dan-webhook-idempotency.md)).
- **Xoay bí mật**: khi đổi secret, nên hỗ trợ giai đoạn chuyển tiếp chấp nhận đồng thời secret mới và secret cũ (thử secret mới trước), tránh cắt đứt đột ngột làm rơi yêu cầu hợp lệ.
- **Biểu diễn chữ ký hex**: `crypto.hmac_sha256` trả về hex chữ thường. Nếu bên gửi dùng hex chữ hoa, cần chuẩn hóa cùng một dạng trước khi so sánh; nếu không, so sánh sẽ thất bại.
- **Nhật ký an toàn**: không ghi `secret`, chữ ký đầy đủ hoặc body chứa dữ liệu nhạy cảm/PII vào log. Chỉ ghi các thông tin tối thiểu như mã trạng thái, mã sự kiện hoặc dấu vết kiểm toán không nhạy cảm.
- **Giới hạn kích thước body**: runtime đã áp giới hạn 8 MiB cho body; không nên tạo thêm bản sao lớn của body trước khi hoàn tất kiểm tra xác thực.
- **Phân tách xác thực và diễn giải**: nên xác thực chữ ký trên body thô trước, chỉ parse/diễn giải JSON sau khi xác thực thành công. Điều này giảm bề mặt xử lý dữ liệu không tin cậy.

## Tài liệu liên quan

- [xu-ly-bao-mat.md](xu-ly-bao-mat.md) — mục 6: quản lý secret và so sánh hằng thời gian (`ct_eq`).
- [xu-ly-http.md](xu-ly-http.md) — mục 8: máy chủ HTTP (`http.serve`, `http.json`).
- [huong-dan-webhook.md](huong-dan-webhook.md) — hướng dẫn nhận webhook và xử lý JSON.
- [xu-ly-rand-va-bam.md](xu-ly-rand-va-bam.md) — các hàm HMAC/SHA trong `std/crypto`.
- [huong-dan-webhook-idempotency.md](huong-dan-webhook-idempotency.md) — chống xử lý trùng yêu cầu webhook.
