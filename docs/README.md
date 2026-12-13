<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Tài liệu ViScript

**Tiếng Việt** · [English](en/README.md) · [日本語](ja/README.md) · [简体中文](zh/README.md) · [한국어](ko/README.md)

| Tệp | Nội dung |
|---|---|
| [`getting-started.md`](getting-started.md) | Bắt đầu nhanh: cài đặt rồi chạy chương trình ViScript đầu tiên. |
| [`hoc-tap/README.md`](hoc-tap/README.md) | Tài liệu học kể chuyện trình kiểm kiểu theo ví dụ (không thay đặc tả `SPEC.md`). |
| [`SPEC-lex.md`](SPEC-lex.md) | Đặc tả từ vựng: token, literal, escape, nội suy, mã lỗi `VS01xx`. |
| [`SPEC.md`](SPEC.md) | Đặc tả ngôn ngữ đầy đủ: cú pháp, kiểu, quyền, CLI, ABI plugin, nền tảng. |
| [`COMPATIBILITY.md`](COMPATIBILITY.md) | Hợp đồng ổn định & tương thích công khai cho `v0.5.0` (phát hành 2026-12-13; SemVer `0.x`). |
| [`phat-hanh-v0.5.0.md`](phat-hanh-v0.5.0.md) | Runbook ngày tag `v0.5.0` (đã phát hành 2026-12-13): thứ tự đổi nhãn/gate/build 4 host/lắp 13 asset/tag/smoke sống (theo `VD-862`; chỉ chạy khi đủ điều kiện + xác nhận cuối). |
| [`BENCHMARKS.md`](BENCHMARKS.md) | Kết quả đo so sánh ViScript (interp/VM) với Python 3 và Rust trên 12 micro-benchmark. |
| [`VISUP.md`](VISUP.md) | Hướng dẫn `visup` (trình quản lý toolchain): cài đặt, lệnh, xác thực, tích hợp. |
| [`ViScript-thiet-ke.md`](ViScript-thiet-ke.md) | Thiết kế ngôn ngữ: kiểu, hàm, module, lỗi, thư viện chuẩn, kiến trúc. |
| [`thu-vien-chuan.md`](thu-vien-chuan.md) | Hướng dẫn dùng 27 module thư viện chuẩn theo tác vụ, kèm ví dụ chạy thật. |
| [`faq.md`](faq.md) | Câu hỏi thường gặp: `size`/`kib`, float, `//`/`%`, `s.len()` vs `byte_len`, check xanh vẫn trap, `main -> Result`, đa ngữ. |
| [`xu-ly-lo-trinh.md`](xu-ly-lo-trinh.md) | Lộ trình học 5 cấp: chạy chương trình đầu → dữ liệu → kiểu/lỗi → hệ thống → dự án, kèm bài tập. |
| [`xu-ly-du-an-mau.md`](xu-ly-du-an-mau.md) | Dự án mẫu end-to-end: CLI CSV→JSON, `args.parse`, cap, `Result`/`?`, `test fn`, bảng bẫy. |
| [`xu-ly-loi-thuong-gap.md`](xu-ly-loi-thuong-gap.md) | Tra lỗi theo mã VS: thông điệp thật, cách sửa, trap runtime, cap/module. |
| [`go-loi-viscript.md`](go-loi-viscript.md) | Playbook gỡ lỗi: phân loại, `check --json`/`explain`/`--fix`, so interp/VM, `--time`, `--dump-deps`, quyền, `watch`/`repl`, `doctor`. |
| [`xu-ly-cong-thuc.md`](xu-ly-cong-thuc.md) | Cookbook 10 công thức: tệp, JSON, CSV, HTTP, SQLite, regex, args, env, async, test. |
| [`xu-ly-json.md`](xu-ly-json.md) | Hướng dẫn thực hành JSON: decode/encode, dot-path, JSON Pointer, merge patch, NDJSON, bẫy. |
| [`xu-ly-csv.md`](xu-ly-csv.md) | Hướng dẫn thực hành CSV: parse/encode, header → records, chọn cột, tổng hợp nhóm, delimiter, ghi theo schema, bẫy. |
| [`huong-dan-etl.md`](huong-dan-etl.md) | Hướng dẫn đầu-cuối ETL: `vis new --template etl`, CSV → nhóm/tổng/sắp xếp → JSON, `proc.exit`, kiểm thử shell, bẫy. |
| [`huong-dan-api-sqlite.md`](huong-dan-api-sqlite.md) | Hướng dẫn đầu-cuối API JSON + SQLite: CRUD `/notes`, `http.json`, `sqlite` tham số hoá, curl, triển khai, bẫy. |
| [`huong-dan-api-validate.md`](huong-dan-api-validate.md) | Hướng dẫn validate JSON đầu vào: `{error, field}`, 400/422/201, trim/độ dài/miền, curl, bẫy. |
| [`huong-dan-http-router.md`](huong-dan-http-router.md) | Hướng dẫn HTTP server nhiều tuyến: khớp `method`/`path`, tham số `:id`, 405/`Allow`, 404 JSON, middleware log, bẫy. |
| [`huong-dan-http-cache.md`](huong-dan-http-cache.md) | Hướng dẫn cache HTTP: ETag SHA-256, `If-None-Match`/`*`, 304, `Cache-Control`/`Vary`, bẫy. |
| [`huong-dan-log-cau-truc.md`](huong-dan-log-cau-truc.md) | Hướng dẫn log có cấu trúc: mức/env, text/JSON, timestamp + `request_id`, `jq`, job/systemd, bẫy. |
| [`huong-dan-csv-sqlite.md`](huong-dan-csv-sqlite.md) | Hướng dẫn đầu-cuối nhập CSV vào SQLite: upsert theo khoá, một transaction, rollback, kiểm thử shell, bẫy. |
| [`huong-dan-sqlite-migration.md`](huong-dan-sqlite-migration.md) | Hướng dẫn migration SQLite: bảng `migration`, transaction, idempotent, baseline DB cũ, bẫy. |
| [`huong-dan-chay-dinh-ky.md`](huong-dan-chay-dinh-ky.md) | Hướng dẫn chạy việc định kỳ: fixed-delay vs fixed-rate, khoá `fs.mkdir` chống chồng, systemd timer/cron, bẫy. |
| [`huong-dan-phan-trang-api.md`](huong-dan-phan-trang-api.md) | Hướng dẫn gọi API phân trang: `next`/cursor, trần trang, `url.join`, lỗi giữa chừng, SSRF, kiểm thử shell. |
| [`huong-dan-cli-todo.md`](huong-dan-cli-todo.md) | Hướng dẫn đầu-cuối CLI: `add/list/done/rm`, JSON `derives`, `proc.exit`, kiểm thử shell, bẫy `push`. |
| [`huong-dan-webhook-idempotency.md`](huong-dan-webhook-idempotency.md) | Hướng dẫn đầu-cuối webhook idempotent: `Idempotency-Key` + SQLite `INSERT OR IGNORE`, 201/200/400, kiểm thử shell, bẫy. |
| [`huong-dan-webhook-hmac.md`](huong-dan-webhook-hmac.md) | Hướng dẫn xác thực webhook bằng HMAC-SHA256: timestamp + body thô, `ct_eq`, cửa sổ 300 s, 401 thống nhất. |
| [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md) | Hướng dẫn thực hành thời gian UTC: from_utc/format/parse_utc, duration, đo monotonic, chia ngày, bẫy. |
| [`xu-ly-chuoi.md`](xu-ly-chuoi.md) | Hướng dẫn thực hành chuỗi: scalar/byte/grapheme, slice, 7 hàm tách, trim/tìm/thay, parse số, đệm, bẫy. |
| [`xu-ly-loi.md`](xu-ly-loi.md) | Hướng dẫn thực hành lỗi: `Option`/`Result`, `?`, `else`, `??`/`?.`, trap vs `Err`, `Error` nominal, bẫy. |
| [`xu-ly-tep.md`](xu-ly-tep.md) | Hướng dẫn thực hành tệp/đường dẫn: `path.*` thuần, đọc/ghi dòng, JSON/byte, list/walk/glob, copy/xoá, `cap` & strict-caps. |
| [`xu-ly-http.md`](xu-ly-http.md) | Hướng dẫn thực hành HTTP client: get/get_resp/get_json, POST/request, timeout, status/header, cap & bẫy; server `http.serve`. |
| [`huong-dan-webhook.md`](huong-dan-webhook.md) | Hướng dẫn đầu-cuối: tạo dự án webhook, handler JSON + `time.parse_with`, curl, test CI, sinh docs HTML, triển khai. |
| [`xu-ly-sqlite.md`](xu-ly-sqlite.md) | Hướng dẫn thực hành SQLite: open/execute/query, RowSet/SqlValue, transaction, metadata, tệp DB & strict-caps. |
| [`xu-ly-regex.md`](xu-ly-regex.md) | Hướng dẫn thực hành regex: is_match/find/captures, thay `$1`, split/escape, cờ inline, giới hạn regex-lite & bẫy ASCII. |
| [`xu-ly-rand-va-bam.md`](xu-ly-rand-va-bam.md) | Hướng dẫn thực hành ngẫu nhiên/băm: rand.seeded, SHA-256/512, HMAC + ct_eq, base64 chuẩn/URL, bytes/hex & bẫy bảo mật. |
| [`xu-ly-cli-va-moi-truong.md`](xu-ly-cli-va-moi-truong.md) | Hướng dẫn thực hành CLI: main(argv), args.parse/help, env, io/stdin/stderr, log, proc.run + cap & mã thoát. |
| [`xu-ly-so-va-tien.md`](xu-ly-so-va-tien.md) | Hướng dẫn thực hành số & tiền: int/float/percent, làm tròn vs to_fixed, chia dư, parse, thống kê, tràn/NaN. |
| [`xu-ly-danh-sach.md`](xu-ly-danh-sach.md) | Hướng dẫn thực hành list/map/set: pipeline, sort_by, group_by/frequency, slice & biên, thứ tự chèn, COW & bẫy. |
| [`xu-ly-kieu-va-match.md`](xu-ly-kieu-va-match.md) | Hướng dẫn thực hành kiểu: record/with/impl, enum + match vét cạn, Option/Result, derives Json/Eq/Show, generic. |
| [`xu-ly-du-an.md`](xu-ly-du-an.md) | Tổ chức dự án: vis new, vis.toml, module/use/pub, test/sem, CI, pkg, entrypoint & strict-caps. |
| [`xu-ly-trait.md`](xu-ly-trait.md) | Hướng dẫn thực hành trait: impl cho nhiều kiểu, method mặc định, derives Show/Eq, dyn Trait, supertrait & bẫy. |
| [`xu-ly-bat-dong-bo.md`](xu-ly-bat-dong-bo.md) | Hướng dẫn thực hành async: Task/await, spawn FIFO, chan send/recv/close, timeout thăm dò, stream & giới hạn. |
| [`xu-ly-cau-hinh.md`](xu-ly-cau-hinh.md) | Hướng dẫn thực hành cấu hình: TOML/INI/dotenv, mặc định, merge_patch, precedence env > file, validate & bẫy. |
| [`xu-ly-url-va-tcp.md`](xu-ly-url-va-tcp.md) | Hướng dẫn thực hành URL/query + TCP loopback: parse/join, query, encode/decode, echo một tiến trình, timeout & cap. |
| [`xu-ly-hieu-nang.md`](xu-ly-hieu-nang.md) | Hiệu năng thực hành: fast-path nối chuỗi, bẫy O(n²), COW list, số đo map/sort/split, stream vs eager. |
| [`xu-ly-kiem-thu.md`](xu-ly-kiem-thu.md) | Kiểm thử thực hành: test fn/assert, fixture .out/.err, filter/shard/jobs/repeat, CI & bẫy. |
| [`xu-ly-ham.md`](xu-ly-ham.md) | Hướng dẫn thực hành hàm/closure: fn, mặc định/named/variadic, đệ quy/generic, lambda, capture, HOF, pipe `|>` & bẫy. |
| [`xu-ly-unicode.md`](xu-ly-unicode.md) | Unicode/tiếng Việt thực hành: byte vs scalar vs grapheme, cắt an toàn, hoa/thường VN, NFC/NFD, sort codepoint & emoji. |
| [`xu-ly-vong-lap.md`](xu-ly-vong-lap.md) | Vòng lặp thực hành: range nửa mở, for list/map/set/stream, while/loop, break/continue, snapshot, cờ thay nhãn. |
| [`xu-ly-map-va-set.md`](xu-ly-map-va-set.md) | Map/set thực hành: thứ tự chèn, get/get_or, COW, merge, toán tử set, map lồng & JSON. |
| [`xu-ly-bien-doi-day.md`](xu-ly-bien-doi-day.md) | Biến đổi dãy nâng cao: zip/enumerate, chunk/windows, flatten/unique/frequency, group_by/partition, binary_search, thống kê. |
| [`xu-ly-generic.md`](xu-ly-generic.md) | Generic thực hành: hàm/record/enum generic, method, lồng & đảo tham số, bound chưa enforce, giới hạn đệ quy kiểu. |
| [`xu-ly-bytes-va-ma-hoa.md`](xu-ly-bytes-va-ma-hoa.md) | Bytes/mã hoá thực hành: literal, hex/list, slice/concat, base64 chuẩn & URL, SHA/HMAC, bẫy JSON lossy. |
| [`xu-ly-bao-mat.md`](xu-ly-bao-mat.md) | Bảo mật thực hành: cap/strict, path traversal & symlink, proc không shell, SQL `?`, TLS, secret, giả bảo mật. |
| [`xu-ly-du-lieu-lon.md`](xu-ly-du-lieu-lon.md) | Dữ liệu lớn: eager I/O, fs.size, đọc/ghi theo dòng, CSV cả tệp, NDJSON, SQLite transaction. |
| [`xu-ly-tu-python.md`](xu-ly-tu-python.md) | Chuyển từ Python: bảng dịch, chuỗi/list/map, `class`→record, exception→`Result`, bẫy truthiness/zip/`//`. |
| [`xu-ly-cheat-sheet.md`](xu-ly-cheat-sheet.md) | Cheat sheet chạy được: biến/kiểu, hàm, record/enum/`match`/`Result`, cap/test, bảng một dòng & bẫy. |
| [`xu-ly-tu-javascript.md`](xu-ly-tu-javascript.md) | Chuyển từ JS/TS: bảng dịch, array pipeline, object→map/record, class→record, Promise→Task, `?.`/`??`. |
| [`xu-ly-tu-rust.md`](xu-ly-tu-rust.md) | Chuyển từ Rust: không borrow/unsafe, COW, struct/enum/impl, Option/Result/`?`, collection, trait/async. |
| [`xu-ly-tu-java.md`](xu-ly-tu-java.md) | Chuyển từ Java: class/record/interface → type/impl/trait, `main(argv)`, `7/2=3.5`, `char`≠`str`, `Map.get` Option, trap không bắt. |
| [`xu-ly-tu-go.md`](xu-ly-tu-go.md) | Chuyển từ Go: không `defer`/`nil`/`:=`, struct/interface → type/trait, `error` → Result, goroutine → spawn/await, kênh. |
| [`xu-ly-tu-c.md`](xu-ly-tu-c.md) | Chuyển từ C/C++: không con trỏ/macro/`++`, struct/class → type/impl, malloc → list/bytes, `sizeof` → `bytes.len`/`str.byte_len`. |
| [`xu-ly-tu-csharp.md`](xu-ly-tu-csharp.md) | Chuyển từ C#/.NET: class/property → type/impl, interface → trait, LINQ → map/filter/sort_by, `T?` → Option, exception → Result. |
| [`xu-ly-tu-kotlin.md`](xu-ly-tu-kotlin.md) | Chuyển từ Kotlin: không `!!`/`copy`/extension, data class → type/impl, nullable → Option, coroutine → async/spawn/await. |
| [`xu-ly-tu-swift.md`](xu-ly-tu-swift.md) | Chuyển từ Swift: struct/class → type, protocol → trait, Optional/`if let`, `throws` → Result, flatMap, async/await. |
| [`phuong-thuc-loi.md`](phuong-thuc-loi.md) | Sổ tay 62 phương thức lõi của list/str/map/set/stream/chan/Span/Error, kèm ví dụ chạy thật. |
| [`han-che-ngon-ngu.md`](han-che-ngon-ngu.md) | Hạn chế ngôn ngữ thường gặp (union type, JSON nội suy, `path`, `T` generic, `dyn`, async) kèm workaround chạy được. |
| [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md) | Chẩn đoán vi/en/ja; `VIS_LANG` cho `vis explain` (ST-680), vì sao **chưa** mở cho runtime, lộ trình 3 pha. |
| [`cli.md`](cli.md) | Sổ tay CLI thực hành: run/check/test/fmt/doc/repl/pkg/plugin/cache và mẫu CI. |
| [`adr/`](adr/) | Sổ quyết định kiến trúc (ADR). |
| [`doc-examples-allow.txt`](doc-examples-allow.txt) | Danh sách khối ví dụ trong thiết kế chưa chạy được (có lý do từng dòng). |

Quy ước: mọi khối mã `vis` trong `ViScript-thiet-ke.md` phải chạy được (kiểm bằng `./vis-dev doc-examples`), trừ khối có tên trong `doc-examples-allow.txt`.

Tài liệu điều khiển dự án (QUEUE, quyết định, báo cáo từng đợt) nằm ở [`../agent/`](../agent/).
