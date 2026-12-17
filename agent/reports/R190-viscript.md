<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R190: Sóng 0.10-1 — Vá review 0.10-0, siết cổng chống trôi phiên bản & dọn drift tài liệu/web

- **Round:** R190 (nối R189)
- **Mốc mã:** `6c24bbd3` (`[ST-1249]` C11/C12 hardening + fixture 62..69 + test UTF-8), **docs/web:** `19cd5985` (`[ST-00]` 0.10-1 fix wording fmt, benchmark yên tĩnh, drift tài liệu/web, VD-931, QUEUE ST-1249/1250)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1249`, `ST-1250` **DONE**; `0.10-1` DONE; không bump/tag phát hành; `blocked: []` (còn mục A0-owned ở §6).

## 1. Bối cảnh

Review độc lập diff `f9eaeac1..5d41763c` (subagent `ses_d7a847133ffeG2jptv9wdDnsJX`) xác nhận
`0.10-0` không có BLOCKER nhưng chỉ ra 3 IMPORTANT: C12 còn bỏ sót phiên bản trần ở tài liệu/web/
VS Code README và phân biệt hoa/thường kém; test `st1247` thiếu ép UTF-8 trên Windows; tài liệu nói
quá phạm vi template của `vis fmt` (fmt chưa có `MsgId`). Audit tài liệu độc lập sau `0.10-0`
(subagent `ses_d7a847132ffe738lVzpY3kzxpx`) phát hiện thêm fallback chẩn đoán đa ngữ lỗi thời,
`derives Json` generic, `std.http.get_json`, đếm `20` thay vì `23` phương thức lõi ở 4 bản dịch,
đường dẫn mã nguồn cũ, nhãn module `std.x` ở web/reference/content và số liệu brand cũ. Sóng
`0.10-1` chỉ sửa cổng/tài liệu/test, không đổi API/runtime/compiler.

## 2. Kết quả theo lát

- **`ST-1249` (`6c24bbd3`, `19cd5985`) — Vá review 0.10-0:**
  - `bin/vis-state-check`: C12 thêm mẫu nhận diện phiên bản trần (`ViScript vX`, `viscript-X.vsix`,
    `--version`, `vis +X`, `vis = "X"`, `"version":"X"`, `--toolchain`, tên archive), không phân
    biệt hoa/thường, nhãn `Version` chỉ khớp đầu dòng, allowlist lịch sử mở rộng (`previous`,
    `older`, `bản cũ`, `tại thời điểm viết bài`, `từ vX`…), quét toàn bộ `docs/**/*.md` hiệu lực,
    **web static `.html`/`.md`** và `editors/vscode/README.md`; so khớp đầy đủ kể cả hậu tố tiền
    phát hành (`0.10.0-rc1`); sửa anchor `docs/thu-vien-chuan.md` non-greedy; C11 thêm mốc
    `editors/vscode/README.md`.
  - Fixture R11 thêm 62..69: lệch tài liệu, tuyên bố cũ hiện hành, lịch sử có nhãn, drift trần
    `ViScript v0.8.0`, ví dụ `--version 0.8.0`, web/VS Code README cũ, tiền phát hành khớp
    (`0.10.0-rc1`); `echo 1..69`, chạy 69/69 PASS.
  - Test `cli_it/st1247_tai_lieu_dong_bo.rs`: ép `PYTHONIOENCODING=utf-8`/`PYTHONUTF8=1` cho
    Windows, kiểm banner `Python 3` khi dò Python, thêm ca drift trần trong docs + web static;
    2/2 PASS.
  - Sửa tài liệu overclaim: `vis fmt` (ST-1220) chưa gắn `MsgId` nên chỉ dùng câu ngắn sổ mã,
    không nằm trong phạm vi 45+625 template — sửa `docs/cli.md` + 4 bản dịch, `chan-doan-da-ngu`,
    `han-che-ngon-ngu`, `thu-vien-chuan`.
  - Thống nhất wording hash `ACTIVE` (`ST-1246` code `4e577ff7`, tag/doc tip `f9eaeac1`); cập nhật
    ảnh chụp benchmark yên tĩnh tại `docs/BENCHMARKS.md`: HEAD `5d41763c`, `runs=5`, `warmup=2`,
    `taskset -c 2`, loadavg `1,10 / 1,09`, VM thắng Python `runtime_ms` **8/12**, log
    `/home/ps/vislogs/bench-v090-quiet.json` sha256 `7b6644bc…` (MD `43886d64…`); lần chạy có tải
    nền `96c58541…` cũng 8/12; giữ mốc lịch sử R174 9/12.
- **`ST-1250` (`19cd5985`) — Dọn drift tài liệu/web theo audit:**
  - `chan-doan-da-ngu`: fallback non-Vi dùng câu ngắn sổ mã (không trộn tiếng Việt), `--long` đủ
    59 mã, đánh dấu mốc lịch sử 40 mã/trap 0.8; `han-che`, `cli` 5 ngữ, `thu-vien-chuan` đồng bộ.
  - `xu-ly-kieu-va-match`: `derives Json` generic hỗ trợ theo thể hiện hóa (ST-871), ghi rõ giới
    hạn đệ quy/`cap`/`Task`; `xu-ly-json`: `http.get_json` sau `use std/http`; `faq`/
    `phuong-thuc-loi`: `std/map.entries`; `stdlib-overview` 4 bản dịch: 23 phương thức lõi
    (Option 10 + Result 13, không còn 20); sửa đường dẫn `tyck/hop/coerce.rs` (2 bài học) và
    `net/mod.rs`; `hoc-tap/04` dùng “Từ v0.8.0 đến nay” thay vì coi 0.8 là hiện hành.
  - Web static/content 5 ngữ: đổi `std.fs/net/proc/sqlite` → `std/fs…`, reference 5 ngữ đổi
    29 nhãn `data-module="std/x"` + `<span>std/x</span>` khớp `vis doc --std` (web-sync vẫn
    khớp API-STD 461/461); sửa comment ví dụ `csv-join.vis` (bỏ câu “chưa có std.io”),
    `http-server-thu-cong.vis` (không còn “đang đề xuất ADR-018”), module names trong
    `examples/README.md` + 3 ví dụ; brand SVG cập nhật `461 hàm · 29 module`.
  - Sổ: thêm `VD-931` (920 mục), `QUEUE` 1648 hàng (`ST-1249`/`ST-1250` DONE), cập nhật
    `ACTIVE`/`STATE`/`ROADMAP`, `DECISIONS-INDEX` regenerate.

## 3. Bằng chứng cổng

- `bash test/fixtures/run_fixtures.sh`: **69/69 PASS** (log `/tmp/opencode/fixtures-st1249.log`).
- `cargo test -p vis-cli --test cli_it st1247_tai_lieu_dong_bo`: **2/2 PASS**.
- `./bin/vis-state-check`: **OK**; `./bin/vis-docs-check --root .`: **OK**;
  `python3 test/web-sync-check.py`: **OK** (reference 461/461); `check_report.py --all`: **PASS**.
- `./vis-dev gate --fast`: **PASS** (log `/home/ps/vislogs/gate-st1249-final.log`).

## 4. Thay đổi hành vi thấy được

Không đổi hành vi ngôn ngữ/runtime/CLI/API/format. `vis-state-check` nghiêm hơn (bắt drift phiên
bản trần ở docs/web/VS Code README, không phân biệt hoa/thường, kiểm cả hậu tố tiền phát hành);
tài liệu/web phản ánh đúng `v0.9.0` và module `std/x`; không đổi `docs/SPEC.md` (A0-owned).

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo ngoài mới, `Value 32B`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`,
`API-STD 461/29`, `API-CODES 59`, R8 `37/40`, max `src/` 848 dòng, `1648` hàng QUEUE (cuối
`ST-1250`), `VD-01..VD-931` (920 mục), tag `v0.9.0` giữ nguyên local (không push, không bump/tag
`0.10.0`). Báo cáo `R190-viscript.{md,json}` + license, journal `2026-12-18-0.10-1-va-review-don-drift.md`.

## 6. Bước kế & chờ A0

- **Chờ A0:** sửa `docs/SPEC.md:1387` (`hiện hành v0.8.0` → `v0.9.0`) và `:1435` (`20 phương thức
  lõi` → `23` nếu xác nhận phạm vi Option+Result); sau đó đưa `docs/SPEC.md` vào C12.
- **Tiếp theo:** với các bugfix code an toàn không đổi API (từ recon 0.9: `str.repeat("", n)`,
  PowerShell completion, truncation 32-bit, csv record sai kiểu, tag `proc.spawn_with`,
  `sqlite.transaction` nuốt lỗi host, placeholder tiếng Việt trong catalog en/ja/zh/ko) sẽ mở
  sóng riêng có test + gate; không bump/tag `0.10.0`/`1.0.0` khi chưa được duyệt.
