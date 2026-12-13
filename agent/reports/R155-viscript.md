<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R155 — Báo cáo ViScript (ST-795..802: ổn định nội suy/đa ngữ, parity toàn bộ `test/sem`, bảng tra + fmt)

- **Round:** R155 (nối R154; `VD-829`..`VD-836`)
- **HEAD:** `f131f8ef` (`git rev-parse --short HEAD` — báo cáo không ghim HEAD hiện tại)
- **Ngày:** 2026-12-13
- **Phạm vi:** hoàn tất ổn định nội suy (escape đơn + lồng), mở `[diagnostics] lang` cho
  `vis explain`, siết thông điệp `cap`/HOF/`.vish`, thêm **công cụ parity interp≡VM** trên toàn
  bộ `test/sem`, bổ sung **bảng tra 54 hàm list + map** và test fmt cho nội suy lồng;
  **không** đổi `VBC1`/`Value`/API-STD.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-STD = 419/27`;
  `API-CODES = 57`; 1 dependency ngoài (`regex-lite`); R8 = 37/40.

## 1. Việc đã xong

| Task | Nội dung | Bằng chứng |
|---|---|---|
| **ST-795** | Nội suy nhận dạng escape `\"…\"`: `{f(\"a}b\")}` không đóng sớm | `st795_noi_suy_chuoi_escape_trong_ngoac` |
| **ST-796** | `vis explain` đọc `[diagnostics] lang` từ `vis.toml`; thứ tự CLI > env > tệp > `vi` | `cli_it::explain::explain_doc_toml_lang` |
| **ST-797** | Escape **lồng** (`f(\"a\\\"b\")`, `\n`, `\\`): đếm cụm backslash, lowerer chỉ giải escape mức ngoài | `st797_noi_suy_escape_long` (6 dạng, hai engine) |
| **ST-798** | `$x`/`$env.NAME` nêu đường thay thế (vẫn `VS0604`) | `types_it::cmd_lower::vish_env_va_bien_phien_goi_y_vs1` |
| **ST-799** | `cap … (read)` nói rõ `read` là mặc định; quyền lạ nêu tên | `types_it::names::cap_quyen_read_va_la_co_goi_y` |
| **ST-800** | HOF lệnh thiếu đối số ở biểu thức ⇒ `VS0401` tại `check`; mẫu Phụ lục B hợp lệ | `cli_it::check::check_hof_lenh_thieu_doi_so_do` |
| **ST-801** | `bin/vis-parity-sem`: mọi `.out`/`.err` của `test/sem` chạy **cả** interp và VM, so byte stdout hoặc exit + mã `VSxxxx` | `./bin/vis-parity-sem --jobs 8` ⇒ **512 ca, 0 lệch** |
| **ST-802** | `fmt` byte-identical + idempotent cho nội suy lồng/escape lồng; bản in ra `check` xanh | `cli_it::fmt_doc_v13::fmt_giu_noi_suy_chuoi_long_va_escape_long` |

Tài liệu cập nhật: `docs/xu-ly-chuoi.md` §6 (biểu thức/nested string/escape lồng/`{expr:.N}`),
`docs/xu-ly-danh-sach.md` §8 (bảng tra 54 hàm `std.list`), `docs/xu-ly-map-va-set.md` §8 (bảng
tra + `map.filter/invert/values_sorted`), `docs/xu-ly-kiem-thu.md` §8 (cách chạy parity),
`docs/ViScript-thiet-ke.md` (Phụ lục B: `time.now()` là ký hiệu thiết kế), `CHANGELOG.md`,
`bin/README.md`, `agent/ROADMAP.md`.

## 2. Bất biến & phạm vi

Không đổi `VBC1 VERSION = 2`, `Value` 32 B, `API-STD = 419/27`, `API-CODES = 57`, schema JSON
diagnostics hay ABI plugin. ST-800 chỉ đổi **thời điểm** báo lỗi (lowerer) và mẫu tài liệu;
ST-795/797 đổi bộ quét nội suy; ST-802 chỉ thêm test; các lát còn lại đổi nguồn/khung thông điệp.

## 3. Đối chiếu audit langA/langB

Đã kiểm lại từng mục còn treo và xác nhận xanh: `fmt +=`/normalize-space, comment dedent,
range pattern `char/str/float/percent/duration`, open range `18..`, lambda trả record, `use .util`,
BOM UTF-8, `..rest`, `spawn 1`, `1_0pct`, `{if …}` trong nội suy, `\"…\"` và escape lồng.
P1/P2 đã được ST-783/784 xử lý trước đó; P3/P7/P8/P9 đóng ở ST-800/docs/ST-799. Không còn mục
audit nào tái hiện được trên HEAD này.

## 4. Cổng và kiểm chứng

- `./vis-dev gate --fast`: **PASS** trên `ps`; `vi-du-smoke 256/256`.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: `lech=0` (seed `3523158054`).
- `./bin/vis-parity-sem --jobs 8`: **512 ca, lệch 0** (407 `.out` + 93 `.err` + `.vish`; bỏ `sqlite/`).
- `vis fmt --check --stat test vi-du`: **1135 tệp, 0 cần sửa**.
- `doc-python-smoke`: **331 khối OK, 2 skip, 0 FAIL**; `vis-docs-check`: OK (719 liên kết).
- `test/report/check_report.py --all`: PASS (151 báo cáo, 1337 hàng QUEUE phủ đủ).

## 5. Chưa làm / ghi nợ (không chặn)

- `vis run`/`check` `message` vẫn tiếng Việt có chủ đích (chờ `MsgId` + tham số); đã cấu hình
  được ngôn ngữ `cause`/`fix` qua `--lang`/`VIS_LANG`/`[diagnostics] lang`.
- Ràng buộc generic `[T: Trait]` mới parse, chưa enforce (dùng `dyn Trait`).
- `.vish`: `$x`/`$env.NAME` là VS1; khai báo phải đứng trước pipeline đầu — ghi rõ trong SPEC §3.6.

## 6. Kế tiếp

- Trước 10:00 Thứ Hai 2026-12-14 JST: chạy lại `gate --fast` + `vis-diff 100k` +
  `vis-parity-sem` trên HEAD cuối; nếu có lát mới thì tạo báo cáo vòng kế tiếp.
- Tiếp tục bổ sung bảng tra/tài liệu khi có nhu cầu thực tế; giữ ưu tiên ổn định ngôn ngữ.
