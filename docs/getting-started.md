<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Bắt đầu nhanh với ViScript

**Tiếng Việt** · [English](en/getting-started.md) · [日本語](ja/getting-started.md) · [简体中文](zh/getting-started.md) · [한국어](ko/getting-started.md)

Từ cài đặt tới chương trình đầu tiên trong khoảng 5 phút. Mọi lệnh dưới đây đã được kiểm
chứng chạy thật (bộ kiểm `test/examples-smoke.sh` trong cổng `gate --fast`).

## 1. Cài đặt

Bộ cài **`visup`** tự tải bản phát hành chính thức, kiểm SHA-256 bắt buộc và đặt lệnh `vis`
vào `PATH` cho bạn (trừ khi truyền `--no-modify-path`). Không cần cài Rust.

### Linux và macOS

```sh
curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh
```

Installer tự cài `visup`, tải toolchain mới nhất của kênh stable và đặt làm mặc định.
Mở lại terminal mới (để nhận `PATH` mới; installer chọn `~/.zshrc`/`~/.bashrc`/`~/.profile` theo `$SHELL`), hoặc thêm `export PATH="$HOME/.vis/bin:$PATH"`
cho terminal hiện tại, rồi kiểm tra:

```sh
vis --version     # vis 0.8.0
visup --version   # visup 0.8.0
```

Cập nhật lên bản mới nhất bất cứ lúc nào: chạy lại một dòng cài đặt ở trên (installer
tự cập nhật cả `visup` lẫn toolchain), hoặc `visup update stable` kèm `visup default stable`.

### Windows (PowerShell)

```powershell
irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1
```

Mở lại PowerShell để nhận `PATH` mới, rồi kiểm tra như trên (`vis --version`).
Từ `ST-873` (`main`), trên Windows `crypto.random_bytes/random_token/uuid_v4` dùng
`ring::rand::SystemRandom` (feature `windows-csprng`); WASI/không bật feature mới trap `VS0604`.
WASI runtime chưa được đo trên Windows.

> **macOS:** bản phát hành có sẵn asset `arm64` và `x86_64` dùng chung một dòng cài đặt ở trên.
> Binary chưa được Apple ký số chính thức; nếu Gatekeeper chặn khi tải bằng trình duyệt,
> gỡ cách ly bằng `xattr -d com.apple.quarantine <đường-dẫn-vis>`. Cài ngoại tuyến bằng
> `--from-dir` / `-FromDir` khi đã có sẵn thư mục chứa binary của nền tảng tương ứng.

## 2. Chương trình đầu tiên

Tạo tệp `chao.vis`:

```python
let ten = "ViScript"
print("Xin chào, {ten}!")
```

Chạy:

```sh
vis run chao.vis
```

Kết quả mong đợi:

```text
Xin chào, ViScript!
```

Ba điểm khác với thói quen từ ngôn ngữ khác: không có null ngầm, giá trị vắng mặt khai kiểu
`int?` rồi xử lý `Some`/`None`; dữ liệu khai bằng `type` và hành vi gắn bằng `impl` thay cho
lớp và kế thừa; đồng thời dùng `spawn`/`await` với kênh `chan`. Tên biến và hàm đặt bằng
tiếng Việt có dấu được luôn. Tour trên web có bài riêng cho từng điểm này
(<https://viscript.vifast.org/guide/tour>).

Thử ngay không cần tạo tệp bằng REPL: `vis repl` (gõ `:type <biểu-thức>` để xem kiểu,
`:quit` để thoát) — hoặc không cần cài đặt gì: đóng gói playground bằng
`bin/vis-web-build --apply` rồi mở `web/dist/` trong trình duyệt (đã triển khai tại
<https://viscript.vifast.org/>).

Chạy ví dụ có sẵn trong repo (cần đã clone mã nguồn):

```sh
vis run web/server/static/content/examples/xin-chao.vis   # Xin chào, ViScript!
vis run web/server/static/content/examples/ham.vis        # Chào Minh, hẹn gặp lại! + 49
```

## 3. Lệnh thường gặp

| Lệnh | Việc |
|---|---|
| `vis run <tệp.vis>` | chạy chương trình |
| `vis check <tệp…>` | kiểm cú pháp + kiểu, không chạy |
| `vis fmt <tệp>` | in bản đã định dạng (ghi đè bằng `--write`, kiểm bằng `--check`) |
| `vis test` | chạy bộ kiểm thử của thư mục/dự án |
| `vis watch <check\|run\|test> <tệp…>` | tự chạy lại khi tệp/thư mục đổi (`--once` cho CI) |
| `vis bundle <tệp.vis> -o <ra.visb>` | đóng gói nhiều tệp thành một `.visb` để phát hành |
| `vis new <thư-mục>` | tạo dự án mẫu (`vis.toml`, `src/`, `tests/smoke.vis`) |
| `vis init [--lib\|--bin]` | khởi tạo `vis.toml` + `.gitignore` tại thư mục hiện có |
| `vis explain <VSxxxx>` | giải thích một mã chẩn đoán |
| `vis --help` | trợ giúp (in ra stdout, exit 0) |

### Mã thoát

| Mã | Ý nghĩa |
|---:|---|
| `0` | chạy sạch |
| `1` | có chẩn đoán (`check`/compiler), `main` trả `Result.Err`, test đỏ, `fmt --check` cần sửa |
| `2` | dùng sai CLI (kể cả `run` gặp lỗi cú pháp/kiểu) |
| `3` | không cưỡng chế được sandbox kernel (cap bị từ chối là `2`/`VS0604`) |
| `4` | `--sandbox-check` không đọc được trạng thái LSM |
| `101` | trap runtime (ví dụ `assert` thất bại, chia cho 0) |
| `130` | Ctrl-C trong REPL |

## 4. Giới hạn thật cần biết

- **Quyền truy cập mặc định bật siết (strict-caps):** chương trình chỉ đọc/ghi/tải mạng trong
  phạm vi đã khai bằng `cap`. Khi học tập với ví dụ đọc tệp tùy ý, chạy tạm bằng
  `vis run --no-strict-caps <tệp>` (chương trình dùng gói `use pkg/...` sẽ được cảnh báo).
- **Parser thu hồi theo câu lệnh:** nhiều lỗi độc lập được báo cùng lúc, sửa từng lỗi được báo rồi chạy lại.
- **JSON trong chuỗi `"..."`:** `{` mở nội suy và `:` bị hiểu là format spec, nên `"{\"a\":1}"`
  báo `VS0412` (gợi ý đã nêu cách sửa). Dùng chuỗi thô `r"""{"a":1}"""` hoặc escape ngoặc
  `"{{\"a\":1}}"`.
- **So sánh `float`:** `0.1 + 0.2 == 0.3` là `false`; dùng sai số (`math.abs(a - b) < 1e-6`).
  `NaN == NaN` cũng là `false`.
- **Tràn `int`:** `vis check` vẫn xanh; lúc chạy tràn là trap `VS0507` (exit `101`). Kiểm biên trước khi cộng/nhân số lớn.
- **Không có kiểu hợp `int | str`:** dùng `enum`/`dyn Trait` hoặc tách hàm — xem
  [`han-che-ngon-ngu.md`](han-che-ngon-ngu.md).
- **`for` chỉ duyệt** `list`/`set`/`map`/`str`/`range`/`stream` (và tuple); `for i in n` báo
  `VS0412` — dùng `for i in 0..n:`.
- **macOS:** xem ghi chú ở mục 1.

## 5. Học tiếp

- Tour ví dụ chạy được ngay: thư mục [`web/server/static/content/examples/`](../web/server/static/content/examples/) — mục lục theo tác vụ ở
  [`web/server/static/content/examples/README.md`](../web/server/static/content/examples/README.md).
- Hướng dẫn thư viện chuẩn (JSON, CSV, HTTP, SQLite, thời gian, regex…):
  [`docs/thu-vien-chuan.md`](thu-vien-chuan.md).
- Xử lý JSON thực hành (dot-path, JSON Pointer, `derives Json`, NDJSON):
  [`docs/xu-ly-json.md`](xu-ly-json.md).
- Xử lý CSV thực hành (header → records, chọn cột, tổng hợp nhóm, ghi theo schema):
  [`docs/xu-ly-csv.md`](xu-ly-csv.md).
- Xử lý thời gian UTC thực hành (from_utc, format/parse, duration, đo monotonic):
  [`docs/xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md).
- Xử lý chuỗi thực hành (Unicode scalar, slice, tách, parse số, đệm):
  [`docs/xu-ly-chuoi.md`](xu-ly-chuoi.md).
- Lộ trình học 5 cấp (kèm bài tập): [`docs/xu-ly-lo-trinh.md`](xu-ly-lo-trinh.md).
- Dự án mẫu end-to-end (CLI CSV→JSON + test): [`docs/xu-ly-du-an-mau.md`](xu-ly-du-an-mau.md).
- Tra lỗi theo mã VS: [`docs/xu-ly-loi-thuong-gap.md`](xu-ly-loi-thuong-gap.md).
- Cookbook 10 công thức ngắn: [`docs/xu-ly-cong-thuc.md`](xu-ly-cong-thuc.md).
- Xử lý lỗi thực hành (`Result`/`Option`, `?`, `else`, `??`/`?.`, trap vs `Err`):
  [`docs/xu-ly-loi.md`](xu-ly-loi.md).
- Xử lý tệp/đường dẫn thực hành (`path.*`, đọc/ghi, JSON/byte, copy/xoá, `cap`):
  [`docs/xu-ly-tep.md`](xu-ly-tep.md).
- HTTP client thực hành (get/get_resp/get_json, POST/request, timeout, cap):
  [`docs/xu-ly-http.md`](xu-ly-http.md).
- Server HTTP + webhook đầu-cuối (JSON, `time.parse_with`, curl, triển khai):
  [`docs/huong-dan-webhook.md`](huong-dan-webhook.md).
- ETL CSV → JSON đầu-cuối (nhóm/tổng/sắp xếp, `proc.exit`, kiểm thử):
  [`docs/huong-dan-etl.md`](huong-dan-etl.md).
- API JSON + SQLite (CRUD `/notes`, `http.json`, `SqlValue`):
  [`docs/huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md).
- Validate JSON đầu vào cho API (`400`/`422`, lỗi theo `field`):
  [`docs/huong-dan-api-validate.md`](huong-dan-api-validate.md).
- HTTP server nhiều tuyến (`:id`, 405/`Allow`, 404 JSON, middleware log):
  [`docs/huong-dan-http-router.md`](huong-dan-http-router.md).
- Cache HTTP (`ETag`, `If-None-Match`, `304`, `Cache-Control`):
  [`docs/huong-dan-http-cache.md`](huong-dan-http-cache.md).
- Log có cấu trúc (mức/env, JSON, timestamp + `request_id`, `jq`):
  [`docs/huong-dan-log-cau-truc.md`](huong-dan-log-cau-truc.md).
- Chạy việc định kỳ (fixed-rate, khoá chống chồng, systemd timer/cron):
  [`docs/huong-dan-chay-dinh-ky.md`](huong-dan-chay-dinh-ky.md).
- Nhập CSV vào SQLite (upsert theo khoá, một transaction, rollback):
  [`docs/huong-dan-csv-sqlite.md`](huong-dan-csv-sqlite.md).
- Migration SQLite (bảng `migration`, transaction, idempotent):
  [`docs/huong-dan-sqlite-migration.md`](huong-dan-sqlite-migration.md).
- Gọi API phân trang (`next`/cursor, trần trang, lỗi giữa chừng):
  [`docs/huong-dan-phan-trang-api.md`](huong-dan-phan-trang-api.md).
- CLI quản lý việc bằng JSON (subcommand, `proc.exit`, kiểm thử shell):
  [`docs/huong-dan-cli-todo.md`](huong-dan-cli-todo.md).
- Webhook idempotent với SQLite (`Idempotency-Key`, `INSERT OR IGNORE`, 201/200):
  [`docs/huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md).
- Xác thực webhook bằng HMAC-SHA256 (timestamp, body thô, `ct_eq`):
  [`docs/huong-dan-webhook-hmac.md`](huong-dan-webhook-hmac.md).
- Gỡ lỗi theo quy trình (`check --json`, `explain`, `--fix`, interp/VM, quyền):
  [`docs/go-loi-viscript.md`](go-loi-viscript.md).
- SQLite thực hành (in-memory, transaction, RowSet, metadata):
  [`docs/xu-ly-sqlite.md`](xu-ly-sqlite.md).
- Regex thực hành (validate, nhóm bắt, thay thế, cờ inline):
  [`docs/xu-ly-regex.md`](xu-ly-regex.md).
- Ngẫu nhiên/băm/base64 thực hành (seed tất định, HMAC, URL-safe):
  [`docs/xu-ly-rand-va-bam.md`](xu-ly-rand-va-bam.md).
- CLI/môi trường/log thực hành (`main(argv)`, `args.parse`, `env`, `io`, `proc`):
  [`docs/xu-ly-cli-va-moi-truong.md`](xu-ly-cli-va-moi-truong.md).
- Số & tiền thực hành (int đồng, làm tròn, phần trăm, parse, thống kê):
  [`docs/xu-ly-so-va-tien.md`](xu-ly-so-va-tien.md).
- Danh sách/map/set thực hành (pipeline, sort_by, group_by, biên, COW):
  [`docs/xu-ly-danh-sach.md`](xu-ly-danh-sach.md).
- Kiểu & match thực hành (record, enum, Option/Result, derives):
  [`docs/xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md).
- Tổ chức dự án (module, test/sem, CI, pkg, vis.toml):
  [`docs/xu-ly-du-an.md`](xu-ly-du-an.md).
- Trait & impl thực hành (method mặc định, derives, dyn Trait):
  [`docs/xu-ly-trait.md`](xu-ly-trait.md).
- Bất đồng bộ thực hành (async/await, spawn, channel, stream):
  [`docs/xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md).
- Cấu hình thực hành (TOML/INI/dotenv, merge, precedence):
  [`docs/xu-ly-cau-hinh.md`](xu-ly-cau-hinh.md).
- URL/query và TCP loopback thực hành:
  [`docs/xu-ly-url-va-tcp.md`](xu-ly-url-va-tcp.md).
- Hiệu năng thực hành (fast-path, O(n²), COW, số đo):
  [`docs/xu-ly-hieu-nang.md`](xu-ly-hieu-nang.md).
- Kiểm thử thực hành (test fn, fixture, shard/jobs, CI):
  [`docs/xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md).
- Hàm/closure thực hành (mặc định, named, variadic, HOF, pipe):
  [`docs/xu-ly-ham.md`](xu-ly-ham.md).
- Unicode và tiếng Việt thực hành (byte/scalar, NFD, sort, emoji):
  [`docs/xu-ly-unicode.md`](xu-ly-unicode.md).
- Vòng lặp thực hành (range, while/loop, break/continue, snapshot):
  [`docs/xu-ly-vong-lap.md`](xu-ly-vong-lap.md).
- Map/set thực hành (thứ tự chèn, COW, toán tử set, JSON):
  [`docs/xu-ly-map-va-set.md`](xu-ly-map-va-set.md).
- Biến đổi dãy nâng cao (zip, chunk, group_by, binary_search, thống kê):
  [`docs/xu-ly-bien-doi-day.md`](xu-ly-bien-doi-day.md).
- Generic thực hành (record/enum generic, method, giới hạn):
  [`docs/xu-ly-generic.md`](xu-ly-generic.md).
- Bytes và mã hoá thực hành (hex, base64, SHA/HMAC):
  [`docs/xu-ly-bytes-va-ma-hoa.md`](xu-ly-bytes-va-ma-hoa.md).
- Bảo mật thực hành (cap, traversal, SQL, TLS, secret):
  [`docs/xu-ly-bao-mat.md`](xu-ly-bao-mat.md).
- Dữ liệu lớn (eager I/O, lô, CSV/NDJSON, SQLite transaction):
  [`docs/xu-ly-du-lieu-lon.md`](xu-ly-du-lieu-lon.md).
- Chuyển từ Python (bảng dịch, class→record, exception→Result, bẫy):
  [`docs/xu-ly-tu-python.md`](xu-ly-tu-python.md).
- Cheat sheet chạy được (5 phút, 4 chương trình):
  [`docs/xu-ly-cheat-sheet.md`](xu-ly-cheat-sheet.md).
- Chuyển từ JavaScript/TypeScript:
  [`docs/xu-ly-tu-javascript.md`](xu-ly-tu-javascript.md).
- Chuyển từ Rust (không borrow/unsafe, COW):
  [`docs/xu-ly-tu-rust.md`](xu-ly-tu-rust.md).
- Từ Java: [`docs/xu-ly-tu-java.md`](xu-ly-tu-java.md).
- Từ Go: [`docs/xu-ly-tu-go.md`](xu-ly-tu-go.md).
- Từ C/C++: [`docs/xu-ly-tu-c.md`](xu-ly-tu-c.md).
- Từ Kotlin: [`docs/xu-ly-tu-kotlin.md`](xu-ly-tu-kotlin.md).
- Từ C#/.NET: [`docs/xu-ly-tu-csharp.md`](xu-ly-tu-csharp.md).
- Từ Swift/iOS: [`docs/xu-ly-tu-swift.md`](xu-ly-tu-swift.md).
- Câu hỏi thường gặp (in ấn `size`, float, `//`/`%`, `s.len()`): [`docs/faq.md`](faq.md).
- Sổ tay CLI thực hành (run/check/test/fmt/pkg/plugin/CI): [`docs/cli.md`](cli.md).
- Sổ tay 62 phương thức lõi (list/str/map/set/stream/chan): [`docs/phuong-thuc-loi.md`](phuong-thuc-loi.md).
- Bảng cú pháp đối chiếu nhanh: [`CHEAT-SHEET-ViScript.md`](../CHEAT-SHEET-ViScript.md).
- Đặc tả ngôn ngữ: [`docs/SPEC.md`](SPEC.md); quản lý phiên bản/cài đặt nâng cao: [`docs/VISUP.md`](VISUP.md).
