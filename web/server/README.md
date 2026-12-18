<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Máy chủ web ViScript (ST-838)

Máy chủ web viết **hoàn toàn bằng ViScript** (`main.vis` + `lib/*.vis`, dùng `std.http` +
`std.sqlite`), thay vai trò bản Python/FastAPI của ViFastOs
(`deploy/vifastos_web/`) cho trang ViScript, với cơ chế quản lý lượt truy cập
gần tương tự `admin_portal.py`:

Kiến trúc tách tệp:

| Tệp | Vai trò |
|---|---|
| `main.vis` | env, router, vòng `http.serve`, ghép các module |
| `lib/db.vis` | mở SQLite, PRAGMA, bảng/index |
| `lib/i18n.vis` | nạp `dist/i18n.json` + manifest `dist/languages.json` + `dist/languages-client.json`, ánh xạ path -> ngữ (tiếng Việt mặc định tại `/`; `/en/`, `/ja/`, `/zh/`, `/ko/`; thêm ngôn ngữ bằng manifest) |
| `lib/content.vis` | route `/guide/<slug>` -> `docs/<lang>/guide/<slug>.md` và `/docs[/<rel>]` / `/<lang>/docs[/<rel>]` -> `docs/<lang|vi>/<rel>.md` hoặc `docs/<rel>.md`, fallback `vi`, viết lại liên kết docs -> route web/GitHub |
| `lib/markdown.vis` | renderer Markdown an toàn cho guide/tài liệu (escaped, lọc scheme, cho phép link tương đối không `./`; marker `<!-- vis:example -->`, `<!-- vis:embed -->`, fence `vis embed`) |
| `lib/headers.vis` | header bảo mật dùng chung |
| `lib/util.vis` | chuỗi/header/form, MIME, kiểm tệp, ánh xạ đường dẫn ngôn ngữ |
| `lib/tracking.vis` | đoán ngôn ngữ (mặc định cuối `vi`), lọc bot, hash khách, ghi bảng `hits` |
| `lib/auth.vis` | cookie phiên HMAC, rate-limit, trang `/login` |
| `lib/admin.vis` | dashboard `/admin` không JS + CSV |
| `lib/ssr.vis` | render guide + tài liệu động từ Markdown vào shell chung; SSR nav (có `Tài liệu/Docs`)/language switcher/hreflang/canonical/JSON-LD từ manifest, sitemap động, i18n + manifest client cho mọi trang |

Thư mục đi kèm: `i18n/*.json` (nguồn chuỗi 5 ngữ) + `i18n/languages.json` (manifest ngôn ngữ/nhãn
điều hướng), `static/` (HTML/CSS/JS, brand, vendor, `templates/guide.html`, 4 thư mục ngữ
`en/ja/zh/ko/`, `content/examples/`), `deploy/` (Dockerfile dev/production, compose và
`vis-web-deploy.sh`). `vis-web-build` đọc từ `static/` rồi ghi `web/dist/`; production đọc
`dist/` + `DOCS_DIR` (Markdown guide).

**URL sạch (tiếng Việt mặc định, 5 ngữ)**: file vẫn là `.html` trong `dist/`, nhưng URL công khai bỏ
`.html` và `index.html` (`/guide/tour`, `/playground`, `/en/`, `/ja/`). Server trả `301` từ URL cũ
(`.html`, `/index.html`, slug VI cũ) sang URL sạch; `sitemap.xml`, canonical, hreflang và mọi link nội bộ
đều dùng URL sạch; `/` là tiếng Việt, `/en/`, `/ja/`, `/zh/`, `/ko/` là các bản dịch.

**Nội dung guide một nguồn (`ST-1284`, 0.11.0)**: nội dung `tour`, `getting-started`,
`common-errors` là Markdown trong `docs/<lang>/guide/*.md` — dùng chung GitHub và website. 15 tệp
HTML nội dung tĩnh cũ đã bị xoá; giữ HTML cho trang chủ, `playground`, `mini-game` và `reference`
(trang tham chiếu sinh từ API). Server render động theo request bằng `lib/content.vis` +
`lib/markdown.vis` + `lib/ssr.vis` vào shell chung `static/templates/guide.html`; thiếu bản dịch
thì fallback `vi`; liên kết tương đối trong Markdown được đổi thành route web (nếu là guide) hoặc
link GitHub (tài liệu/tệp kho khác). Chỉ thị thân thiện GitHub:
`<!-- vis:example id="..." -->` và `<!-- vis:embed title="..." -->` (hoặc fence `vis embed`).
`DOCS_DIR` (mặc định `./docs`) trỏ tới thư mục tài liệu; deploy production chép `docs/` vào
`/app/docs` và đặt `DOCS_DIR=/app/docs`.

**Toàn bộ tài liệu `docs/` trên web (`ST-1287`, 0.12.0)**: ngoài 3 guide, server render động mọi
tài liệu Markdown trong `docs/` qua các route:
- `/docs` (mục lục `docs/README.md`), `/docs/<rel>` cho bản tiếng Việt (`docs/vi/<rel>.md` rồi
  `docs/<rel>.md`), ví dụ `/docs/cli`, `/docs/SPEC`, `/docs/hoc-tap/README`, `/docs/adr/ADR-018-http-serve`;
- `/en/docs`, `/ja/docs`, `/zh/docs`, `/ko/docs` và `/<lang>/docs/<rel>`: ưu tiên bản dịch
  `docs/<lang>/<rel>.md`, thiếu thì fallback `vi` (`docs/vi/<rel>.md` rồi `docs/<rel>.md`);
- 3 guide `/guide/<slug>` + `/<lang>/guide/<slug>` giữ nguyên; không tạo HTML nội dung tĩnh nào
  cho docs; route `/docs/guide/...` bị chặn để không trùng guide.
Liên kết `.md` tương đối trong tài liệu được viết lại thành route web (guide/docs); tệp ngoài
`docs/` hoặc không phải `.md` vẫn trỏ GitHub. Mỗi trang docs có canonical trỏ bản nguồn thực sự
được dùng, `hreflang` chỉ liệt kê bản dịch có thật + `x-default` (ưu tiên `vi`, nếu tài liệu chỉ
có ở ngôn ngữ khác thì dùng ngôn ngữ đó), language switcher trỏ về mục lục ngôn ngữ đích khi
không có bản dịch thay vì link 404. `/sitemap.xml` sinh động: giữ URL tĩnh hiện có và thêm URL
canonical của mọi tài liệu docs (trừ `archive/` và guide đã có). Nav 5 ngữ có mục `Tài liệu`/`Docs`
trên cả trang tĩnh lẫn SSR. `DOCS_DIR` (mặc định `./docs`) là nguồn duy nhất.

**Tìm kiếm tài liệu trên website (`ST-1298`, `VD-952`)**: `bin/vis-web-build` sinh tĩnh
`dist/search-index.json` từ toàn bộ `docs/**/*.md` (151 tệp, trường `source/lang/key/route/title/snippet/headings/body/archive`)
theo đúng route web `/guide/...`, `/docs/...`, `/<lang>/docs/...`; tài liệu `archive/` được đánh dấu
`archive: true`. Trang `/search` + 5 ngữ `/en/search`, `/ja/search`, `/zh/search`, `/ko/search` là
HTML layout/ứng dụng tĩnh (không sinh HTML nội dung docs tĩnh), tải chỉ mục bằng `static/search.js`:
tìm client-side theo tiêu đề + nội dung (không phân biệt hoa/thường, bỏ dấu tiếng Việt), lọc theo
ngôn ngữ trang và fallback `vi` (badge "Bản gốc tiếng Việt"), link tới route đúng ngữ/fallback;
mọi dữ liệu render qua `textContent`/`createElement` (không `innerHTML`, an toàn XSS). Không có API
máy chủ mới, không thêm dependency Cargo/JS. Nav 5 ngữ có mục `Tìm kiếm/Search` (`nav.search` trong
manifest), sitemap có 5 URL `/search`, SSR chèn JSON-LD `WebPage` + `SearchAction` cho `/search`.
Nhãn/placeholder/trạng thái 5 ngữ nằm trong `web/server/i18n/<lang>.json` (122 khóa/ngữ).

**Thêm ngôn ngữ tài liệu**: thêm `docs/<lang>/guide/*.md`, `web/server/i18n/<lang>.json` (cùng tập
khóa) và một mục trong `web/server/i18n/languages.json` (mã, locale, `githubUrl`, `countries`,
nhãn điều hướng + nhãn menu). Build đọc manifest để sinh `dist/languages.json` +
`dist/languages-client.json` + `dist/i18n.json`; renderer/route/JS không cần sửa.
Toàn bộ nav, language switcher, `hreflang`, `canonical`, meta và nội dung guide là **HTML SSR**
(server trả `Content-Language`); JS chỉ còn progressive enhancement, không chuyển hướng ngôn ngữ
phía client (đã bỏ `lang-detect.js`; redirect ngôn ngữ do server dùng cookie > IP > `Accept-Language`).
Nút GitHub trên trang `/`, `/en/`, `/ja/`, `/zh/`, `/ko/` trỏ lần lượt repo gốc hoặc
`README.en|ja|zh|ko.md` theo `githubUrl` trong manifest.

**i18n server-side**: nguồn chuỗi là `web/server/i18n/<lang>.json` (122 khóa/ngữ).
`vis-web-build` sinh `dist/i18n.json` và nhúng **đúng bảng của trang** vào
`<script type="application/json" id="vis-i18n">` trong `<head>`; `lib/ssr.vis` chèn
tương tự nếu template chưa có. `web/server/static/i18n.js` chỉ đọc bảng do server chọn.
Vì vậy HTML đầu tiên đã có dữ liệu ngôn ngữ của trang, bot không phải chạy JS để đổi ngữ; client cũng nhẹ hơn.

Các tính năng quản trị:

| Tính năng | Cách làm |
|---|---|
| Bảng `hits` (site, ts, day, hour, path, status, visitor, referer, device, browser, lang, source) | SQLite, WAL, 3 index như portal gốc |
| Khách duy nhất theo ngày | `visitor = sha256(sha256(site\|day\|salt) + ip + "\|" + ua)[:20]` - không lưu IP thô |
| Lọc bot | Bảng token BOT_RE (bot/crawl/headless/curl/…); bỏ qua tài nguyên tĩnh, `/admin`, `/login`, lỗi 5xx |
| IP khách | `X-Forwarded-For` → `X-Real-IP` → `unknown` (HttpReq không có peer addr) |
| Đăng nhập `/login` | Cookie phiên `vf_admin` ký HMAC-SHA256 (không bảng session), đổi mật khẩu vô hiệu mọi phiên; rate-limit 6 lần/600s/IP vào bảng `login_attempts`; form percent-decode đúng (`!` -> `%21`), chặn `next` mở redirect |
| Favicon admin | `/login` và `/admin` trỏ `/brand/viscript-icon.svg` + PNG 192 + apple-touch-icon |
| CSV an toàn | Bọc RFC 4180 và chặn formula injection (`= + - @`, tab/CR) để mở bằng Excel/LibreOffice |
| Dashboard `/admin` | Không JS: hôm nay/7n/30n + khách, biểu đồ 24 giờ & 14 ngày (ký tự khối), top trang/referrer/thiết bị/trình duyệt/ngôn ngữ, lượt gần nhất |
| Xuất CSV | `/admin/stats.csv` (30 ngày), `/admin/export.csv` (toàn bộ hits) |
| Múi giờ admin | Cookie `vis-tz` (phút lệch UTC) + `vis-tz-name` (IANA, `static/admin/timezone.js` tự đặt theo trình duyệt) → fallback `ADMIN_TZ_OFFSET` (giờ); `/admin?tz=server` chọn máy chủ, `/admin?tz=auto` trở lại theo trình duyệt; dashboard và `stats.csv` tổng hợp theo ngày/giờ địa phương từ cột `ts` UTC, hiển thị `UTC±HH:MM · tên múi giờ` |
| Đoán ngôn ngữ mặc định khi vào `/` | SSR/server-side: cookie `vis-lang` > IP (`CF-IPCountry`/`X-Country-Code`) > `Accept-Language` > `vi`; không chuyển hướng ngôn ngữ bằng JS client (đã bỏ `lang-detect.js`; `tools/lang-detect.vis` là tài liệu quy tắc) |

## Chạy thử cục bộ

```sh
./bin/vis-web-build --apply   # sinh web/dist (tĩnh) - server đọc STATIC_DIR
DATA_DIR=/tmp/visdata STATIC_DIR=./web/dist ADMIN_PASSWORD=đổi-mật-khẩu-thật PORT=8090 \
  ./target/release/vis run --no-strict-caps --unlimited-budget web/server/main.vis
curl -s http://127.0.0.1:8090/healthz
curl -s -H "CF-IPCountry: KR" -o /dev/null -w "%{redirect_url}\n" http://127.0.0.1:8090/
```

`BIND_HOST` mặc định `127.0.0.1`; đặt `0.0.0.0` khi cần truy cập từ LAN/container (VD-867).
`--unlimited-budget` cần cho tiến trình server dài hạn đã tin cậy (như Dockerfile production):
ngân sách ngữ nghĩa mặc định 40M dùng chung cả phiên sẽ cạn sau khoảng vài chục lượt render
tài liệu lớn và trả 500; tắt ngân sách ngữ nghĩa không ảnh hưởng sandbox/cap của mã người dùng.
Từ `ST-1296`/`0.12.0`, `http.serve`/`http.serve_once` đặt lại **fuel an toàn VM** (100M lệnh)
trước mỗi handler để server không chết vì tổng lệnh tích lũy; ngân sách ngữ nghĩa vẫn theo phiên
(`--max-budget`/`--unlimited-budget` giữ nguyên hợp đồng).

## Quyền tối thiểu khi sản xuất (`--grant`)

`main.vis` hiện phải chạy `--no-strict-caps` vì `std.sqlite` file-backed **từ chối** khi có
`cap` khai báo (VD-241 §8: chưa có bằng chứng kiểm soát journal/WAL/temp). Đừng bù bằng cách
mở rộng quyền OS; thay vào đó giữ đúng ba lớp:

- chạy dưới user riêng (`visweb`), `DATA_DIR` quyền `0700`, `STATIC_DIR` chỉ đọc;
- container chỉ `expose` cổng nội bộ; Traefik của Coolify lo TLS/HTTP2 và không expose
  thẳng cổng ViScript ra Internet;
- `--no-strict-caps` chỉ cho tiến trình server đã tin cậy này, không dùng cho mã người dùng.

Khi `std.sqlite` mở cap (ST-849), lệnh sản xuất tối thiểu sẽ là:

```sh
DATA_DIR=/srv/visdata STATIC_DIR=/srv/web \
  vis run --grant data=/srv/visdata --grant static=/srv/web --unlimited-budget web/server/main.vis
```

`--grant` **thay** root của cap đã khai, không thêm quyền mới; `DATA_DIR`/`STATIC_DIR` phải
trùng đúng root được grant.

## Thân nhị phân (ảnh, font, wasm)

`http.resp_bytes(status, headers, body: bytes)` (ST-842/ADR-020) gửi **byte thô** trực tiếp:
runtime tự tính `Content-Length`, bỏ header khung do handler đặt và ghi nguyên byte. `main.vis`
dùng `fs.read_bytes` + `bytes.from_list` cho `.png`, `.jpg`, `.ico`, `.woff2`, `.zip`, `.gz` và
`.wasm` (`Content-Type: application/wasm`); nhờ vậy favicon/`og:image`/WASM chạy trực tiếp bằng
ViScript, không tăng 33% base64.

- `X-Vis-Body-Encoding: base64` là **legacy**, chỉ còn cho handler cũ trả `str`; handler mới
  dùng `http.resp_bytes`. Đừng đặt header này cho HTML/CSS/JS.
- `http.resp` (`str`) giữ nguyên; `web/server/static/worker.js` đọc wasm bằng `arrayBuffer`/`compileStreaming`,
  không còn nhánh `b64:`.

`http.serve` (ST-842) phục vụ **nhiều kết nối** bằng event loop một luồng: client chậm gửi
header không chặn client khác; handler vẫn chạy tuần tự nên handler CPU-heavy chặn cả server
(giới hạn kiến trúc, xem ADR-020 §3.3). Signal `SIGINT`/`SIGTERM` không drain được dưới bất biến
0 unsafe/0 dep; process manager dừng ngay, test dùng `http.serve_once`.

## Docker

- `web/server/deploy/Dockerfile.dev` là image **dev**: tự cài Rust 1.100.1 bằng rustup và
  biên dịch `vis`; tiện cho máy sạch nhưng chậm.
- `web/server/deploy/Dockerfile` là image **production**: nhận `vis` release đã build sẵn,
  `main.vis`, `lib/`, `i18n/`, `docs/` và `web/dist` từ `vis-web-deploy.sh`, chạy với người dùng
  `visweb` (uid 10001). Dữ liệu SQLite nằm trong named volume `/app/data`.
- `web/server/deploy/docker-compose.yml` chỉ có một service ViScript; Traefik của Coolify
  trên cùng host lo TLS/HTTP2. Không còn nginx. ViScript bind `0.0.0.0:8080` trực tiếp
  (VD-867) nên không cần socat/relay TCP.

Chạy thử image dev tại máy:

```sh
./bin/vis-web-build --apply
docker build -f web/server/deploy/Dockerfile.dev -t viscript-web-vis .
docker run -d --name viscript-web-vis \
  -e ADMIN_PASSWORD=đổi-mật-khẩu-thật -e STATS_SALT=$RANDOM-$RANDOM \
  -v $PWD/web/dist:/app/web/dist:ro -v $PWD/data:/app/data \
  -p 127.0.0.1:8090:8090 viscript-web-vis
```

## Kiểm nhanh

```sh
# unit test form decode (không cần DB)
./target/debug/vis test --no-strict-caps web/server/lib/util.vis

# từ build dist đã có:
VIS=./target/debug/vis bash test/examples-smoke.sh
VIS=./target/debug/vis bash test/csv-join-smoke.sh
```
