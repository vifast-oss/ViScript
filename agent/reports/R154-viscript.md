<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R154 — Báo cáo ViScript (ST-795..801: nội suy escape lồng, đa ngữ `explain`, parity toàn bộ `test/sem`)

- **Round:** R154 (nối R153; `VD-829`..`VD-835`)
- **HEAD:** `96f03d9d` (`git rev-parse --short HEAD` — báo cáo không ghim HEAD hiện tại)
- **Ngày:** 2026-12-13
- **Phạm vi:** tiếp tục **ổn định ngôn ngữ** theo audit A/B, hoàn tất nội suy escape lồng,
  mở `[diagnostics] lang` cho `vis explain`, siết thông điệp `cap`/HOF, thêm công cụ khoá
  parity interp ≡ VM trên toàn bộ fixture; **không** đổi `VBC1`/`Value`/API-STD.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-STD = 419/27`;
  `API-CODES = 57`; 1 dependency ngoài (`regex-lite`); R8 = 37/40.

## 1. Việc đã xong

| Task | Nội dung | Bằng chứng |
|---|---|---|
| **ST-795** | Nội suy nhận dạng escape `\"…\"`: `{f(\"a}b\")}` không đóng sớm; `{f(\"a\nb\")}` giữ newline cho parser fragment | `st795_noi_suy_chuoi_escape_trong_ngoac` (hai engine) |
| **ST-796** | `vis explain` đọc `[diagnostics] lang` từ `vis.toml` gần thư mục hiện tại khi thiếu `--lang`/`VIS_LANG`; thứ tự CLI > env > tệp > `vi` | `cli_it::explain::explain_doc_toml_lang` |
| **ST-797** | Escape **lồng** (`f(\"a\\\"b\")`, `\n`, `\\`): ba bộ quét đếm cụm backslash (n/2 lẻ ⇒ nháy là nội dung, chẵn ⇒ đóng/mở chuỗi lồng); lowerer chỉ giải escape **mức ngoài** | `st797_noi_suy_escape_long` (6 dạng, hai engine) |
| **ST-798** | `$x`/`$env.NAME` vẫn `VS0604` nhưng nêu đường thay thế (`x` trực tiếp; `env.get_or(\"NAME\", \"\")` + `use std.env`) | `types_it::cmd_lower::vish_env_va_bien_phien_goi_y_vs1` |
| **ST-799** | `cap … (read)` nói rõ `read` là **mặc định**, bỏ `(read)`; quyền lạ nêu tên + “chỉ có `(write)`” | `types_it::names::cap_quyen_read_va_la_co_goi_y` |
| **ST-800** | HOF lệnh (`sort_by`/`where`/`each`/`select`/`get`) gọi ở biểu thức với 0–1 đối số ⇒ `VS0401` tại `check` (hết “xanh rồi trap `VS0501`”); mẫu Phụ lục B đổi sang `sort_by(xs, khoá, --desc)`, regen fixture | `cli_it::check::check_hof_lenh_thieu_doi_so_do`; `types_it` 227/227 |
| **ST-801** | `bin/vis-parity-sem`: chạy mọi `<ca>.out`/`<ca>.err` dưới `test/sem` trên **cả** `--interp` và `--vm`, so byte stdout hoặc exit + mã `VSxxxx`; `--filter`/`--jobs`; lệch ⇒ exit 1, 0 ca khớp ⇒ exit 2 | `./bin/vis-parity-sem --jobs 8` ⇒ **512 ca, 0 lệch** |

Tài liệu cập nhật: `docs/xu-ly-chuoi.md` §6 (biểu thức/nested string/escape lồng/`{expr:.N}`),
`docs/xu-ly-kiem-thu.md` §8 (cách chạy parity), `docs/cli.md`, `docs/chan-doan-da-ngu.md`,
`docs/xu-ly-cau-hinh.md` (thứ tự `--lang` > `VIS_LANG` > `vis.toml` > `vi`), `CHANGELOG.md`
(4 mục cho ST-785..801), `bin/README.md`.

## 2. Bất biến & phạm vi

Không đổi `VBC1 VERSION = 2`, `Value` 32 B, `API-STD = 419/27`, `API-CODES = 57`, schema JSON
diagnostics hay ABI plugin. ST-800 chỉ đổi **thời điểm** báo lỗi (lowerer) và mẫu tài liệu;
ST-795/797 chỉ đổi bộ quét nội suy; ST-796/798/799 chỉ đổi nguồn/khung thông điệp.

## 3. Đối chiếu audit langA/langB

Đã kiểm lại từng mục còn treo và xác nhận xanh: `fmt +=`/normalize-space, comment dedent,
range pattern `char/str/float/percent/duration`, open range `18..`, lambda trả record, `use .util`,
BOM UTF-8, `..rest`, `spawn 1`, `1_0pct`, `{if …}` trong nội suy, `\"…\"` và escape lồng.
P1/P2 (named arg cho builtin, cờ `--desc` trần) đã được ST-783/784 xử lý trước đó; P3/P7/P8/P9
đóng ở ST-800/docs/ST-799. Không còn mục audit nào tái hiện được trên HEAD này.

## 4. Cổng và kiểm chứng

- `./vis-dev gate --fast`: **PASS** trên `ps`; `vi-du-smoke 256/256`.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: `lech=0` sau ST-800 (seed `3523158054`).
- `./bin/vis-parity-sem --jobs 8`: **512 ca, lệch 0** (407 ca `.out` + 93 ca `.err` + `.vish`;
  bỏ nhóm `sqlite/`).
- `vis fmt --check --stat test vi-du`: **1135 tệp, 0 cần sửa**.
- `doc-python-smoke`: **330 khối OK, 2 skip, 0 FAIL**; `vis-docs-check`: OK.
- `test/report/check_report.py --file agent/reports/R154-viscript.json`: PASS (1336 hàng QUEUE).

## 5. Chưa làm / ghi nợ (không chặn)

- `vis run`/`check` `message` vẫn tiếng Việt có chủ đích (chờ `MsgId` + tham số); đã cấu hình
  được ngôn ngữ `cause`/`fix` qua `--lang`/`VIS_LANG`/`[diagnostics] lang`.
- Ràng buộc generic `[T: Trait]` mới parse, chưa enforce (dùng `dyn Trait`).
- `.vish`: `$x`/`$env.NAME` là VS1; khai báo phải đứng trước pipeline đầu — ghi rõ trong SPEC §3.6.
- Nội suy đã xử lý escape lồng; không còn nợ escape.

## 6. Kế tiếp

- Trước 10:00 Thứ Hai 2026-12-14 JST: chạy lại `gate --fast` + `vis-diff 100k` +
  `vis-parity-sem` trên HEAD cuối, cập nhật báo cáo nếu có lát mới, dọn worktree/nhánh theo `VD-288`.
- Tiếp tục bổ sung ví dụ/tài liệu khi có nhu cầu thực tế; giữ ưu tiên ổn định ngôn ngữ.
