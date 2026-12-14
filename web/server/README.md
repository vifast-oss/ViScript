<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Máy chủ web ViScript (ST-838)

Máy chủ web viết **hoàn toàn bằng ViScript** (`main.vis`, dùng `std.http` +
`std.sqlite`), thay vai trò bản Python/FastAPI của ViFastOs
(`deploy/vifastos_web/`) cho trang ViScript, với cơ chế quản lý lượt truy cập
gần tương tự `admin_portal.py`:

| Tính năng | Cách làm |
|---|---|
| Bảng `hits` (site, ts, day, hour, path, status, visitor, referer, device, browser, lang, source) | SQLite, WAL, 3 index như portal gốc |
| Khách duy nhất theo ngày | `visitor = sha256(sha256(site\|day\|salt) + ip + "\|" + ua)[:20]` - không lưu IP thô |
| Lọc bot | Bảng token BOT_RE (bot/crawl/headless/curl/…); bỏ qua tài nguyên tĩnh, `/admin`, `/login`, lỗi 5xx |
| IP khách | `X-Forwarded-For` → `X-Real-IP` → `unknown` (HttpReq không có peer addr) |
| Đăng nhập `/login` | Cookie phiên `vf_admin` ký HMAC-SHA256 (không bảng session), đổi mật khẩu vô hiệu mọi phiên; rate-limit 6 lần/600s/IP vào bảng `login_attempts` |
| Dashboard `/admin` | Không JS: hôm nay/7n/30n + khách, biểu đồ 24 giờ & 14 ngày (ký tự khối), top trang/referrer/thiết bị/trình duyệt/ngôn ngữ, lượt gần nhất |
| Xuất CSV | `/admin/stats.csv` (30 ngày), `/admin/export.csv` (toàn bộ hits) |
| Đoán ngôn ngữ mặc định khi vào `/` | Cookie đã chọn > IP (header `CF-IPCountry`/`X-Country-Code`) > trình duyệt > `vi`; bản tĩnh dùng `web/lang-detect.js` (logic nguồn: `tools/lang-detect.vis`) |

## Chạy thử cục bộ

```sh
./bin/vis-web-build --apply   # sinh web/dist (tĩnh) - server đọc STATIC_DIR
DATA_DIR=/tmp/visdata STATIC_DIR=./web/dist ADMIN_PASSWORD=đổi-mật-khẩu-thật PORT=8090 \
  ./target/release/vis run --no-strict-caps web/server/main.vis
curl -s http://127.0.0.1:8090/healthz
curl -s -H "CF-IPCountry: KR" -o /dev/null -w "%{redirect_url}\n" http://127.0.0.1:8090/
```

## Quyền tối thiểu khi sản xuất (`--grant`)

`main.vis` hiện phải chạy `--no-strict-caps` vì `std.sqlite` file-backed **từ chối** khi có
`cap` khai báo (VD-241 §8: chưa có bằng chứng kiểm soát journal/WAL/temp). Đừng bù bằng cách
mở rộng quyền OS; thay vào đó giữ đúng ba lớp:

- chạy dưới user riêng (`visweb`), `DATA_DIR` quyền `0700`, `STATIC_DIR` chỉ đọc;
- nginx phục vụ tĩnh và proxy động, không expose cổng ViScript ra ngoài;
- `--no-strict-caps` chỉ cho tiến trình server đã tin cậy này, không dùng cho mã người dùng.

Khi `std.sqlite` mở cap (ST-849), lệnh sản xuất tối thiểu sẽ là:

```sh
DATA_DIR=/srv/visdata STATIC_DIR=/srv/web \
  vis run --grant data=/srv/visdata --grant static=/srv/web web/server/main.vis
```

`--grant` **thay** root của cap đã khai, không thêm quyền mới; `DATA_DIR`/`STATIC_DIR` phải
trùng đúng root được grant.

## Giới hạn đã biết (thân phản hồi là `str`)

`http.serve` của ViScript chỉ trả thân dạng chuỗi UTF-8:

- `.wasm` được phục vụ dạng text `b64:<base64>`; `web/worker.js` tự giải mã khi
  thấy tiền tố này (đường nginx nhị phân vẫn hoạt động như cũ).
- Ảnh nhị phân (`.png`, `.jpg`, `.ico`, `.woff2`) trả **501** ở chế độ thuần
  ViScript. Topology production khuyến nghị: nginx (đang chạy) phục vụ tĩnh +
  proxy các tuyến động (`/admin`, `/login`, `/api/track`, `/healthz`) sang máy
  chủ ViScript - khi đó ảnh/WASM đi đường nginx như hiện tại, còn thống kê và
  quản trị nằm trong tiến trình ViScript + SQLite.

## Docker

`Dockerfile` tự cài Rust 1.100.1 bằng rustup, biên dịch `vis`, chạy máy chủ ở
phía dưới với người dùng `visweb` (uid 10001). Dữ liệu nằm ở `/app/data`
(bind mount, quyền sở hữu uid này):

```sh
docker build -f web/server/Dockerfile -t viscript-web-vis .
docker run -d --name viscript-web-vis \
  -e ADMIN_PASSWORD=đổi-mật-khẩu-thật -e STATS_SALT=$RANDOM-$RANDOM \
  -v $PWD/web/dist:/app/web/dist:ro -v $PWD/data:/app/data \
  -p 127.0.0.1:8090:8090 viscript-web-vis
```
