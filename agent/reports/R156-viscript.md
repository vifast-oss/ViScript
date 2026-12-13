<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R156 — Báo cáo ViScript (ST-795..803: nội suy escape lồng, đa ngữ, parity-sem, sentinel range mở)

- **Round:** R156 (nối R155; `VD-829`..`VD-837`)
- **HEAD:** `5b83e8a1` (`git rev-parse --short HEAD` — báo cáo không ghim HEAD hiện tại)
- **Ngày:** 2026-12-13
- **Phạm vi:** hoàn tất ổn định nội suy, `[diagnostics] lang` cho `explain`, thông điệp `cap`/HOF/
  `.vish`, **parity toàn bộ `test/sem`**, test `fmt` cho nội suy lồng; thêm fixture range kiểu +
  range mở và **vá decode** sentinel `u32::MAX` (roundtrip VBC1). Không đổi `VBC1`/`Value`/API-STD.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-STD = 419/27`;
  `API-CODES = 57`; 1 dependency ngoài (`regex-lite`); R8 = 37/40.

## 1. Việc đã xong

| Task | Nội dung | Bằng chứng |
|---|---|---|
| **ST-795** | Nội suy escape `\"…\"` trong `{…}` | `st795_noi_suy_chuoi_escape_trong_ngoac` |
| **ST-796** | `vis explain` đọc `[diagnostics] lang`; CLI > env > tệp > `vi` | `explain_doc_toml_lang` |
| **ST-797** | Escape **lồng** (đếm cụm backslash; lowerer chỉ giải escape mức ngoài) | `st797_noi_suy_escape_long` |
| **ST-798** | `$x`/`$env.NAME` nêu đường thay thế (vẫn `VS0604`) | `vish_env_va_bien_phien_goi_y_vs1` |
| **ST-799** | `cap … (read)` nói rõ `read` là mặc định | `cap_quyen_read_va_la_co_goi_y` |
| **ST-800** | HOF lệnh thiếu đối số ở biểu thức ⇒ `VS0401` tại `check` | `check_hof_lenh_thieu_doi_so_do` |
| **ST-801** | `bin/vis-parity-sem` — mọi `.out`/`.err` của `test/sem` chạy cả interp và VM | **514 ca, 0 lệch** |
| **ST-802** | `fmt` byte-identical + idempotent cho nội suy lồng/escape lồng | `fmt_giu_noi_suy_chuoi_long_va_escape_long` |
| **ST-803** | `decode` chấp sentinel `u32::MAX` của `18..` (cùng luật verify/VM); 2 fixture range kiểu + mở; test đích | `range_mo_sentinel_qua_encode_decode`; `bytecode_it` 110/110 |

Tài liệu: `xu-ly-chuoi.md` §6 (biểu thức/nested/escape/`{expr:.N}`), `xu-ly-danh-sach.md` §8 (bảng
54 hàm), `xu-ly-map-va-set.md` §8 (bảng map + `filter/invert/values_sorted`), `xu-ly-kiem-thu.md`
§8 (parity), `ViScript-thiet-ke.md` (Phụ lục B), `CHANGELOG.md`, `bin/README.md`, `ROADMAP.md`.

## 2. Bất biến & phạm vi

Không đổi `VBC1 VERSION = 2`, `Value` 32 B, `API-STD = 419/27`, `API-CODES = 57`, schema JSON
diagnostics hay ABI plugin. ST-803 chỉ nới `decode` đúng ngữ nghĩa sentinel đã có trong `verify`/VM.

## 3. Đối chiếu audit langA/langB

Các mục audit còn treo đã xanh: `fmt +=`/normalize-space, comment dedent, range pattern
`char/str/float/percent/duration`, open range `18..`, lambda trả record, `use .util`, BOM,
`..rest`, `spawn 1`, `1_0pct`, `{if …}`, `\"…\"` và escape lồng. ST-803 phát hiện thêm lỗi
`decode` cho open-range khi đưa fixture vào roundtrip toàn bộ và đã vá.

## 4. Cổng và kiểm chứng

- `./vis-dev gate --fast`: **PASS**; `vi-du-smoke 256/256`.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: `lech=0` (seed `3523158054`) sau ST-803.
- `./bin/vis-parity-sem --jobs 8`: **514 ca, lệch 0**.
- `vis fmt --check --stat test vi-du`: **1135 tệp, 0 cần sửa**.
- `doc-python-smoke`: **331 khối OK, 2 skip**; `vis-docs-check`: OK.
- `test/report/check_report.py --all`: PASS (153 báo cáo, 1338 hàng QUEUE phủ đủ).

## 5. Ghi nợ (không chặn)

- `message`/trap runtime vẫn tiếng Việt có chủ đích (chờ `MsgId`); `cause`/`fix` và `explain`
  đã cấu hình được qua `--lang`/`VIS_LANG`/`[diagnostics] lang`.
- Generic bound `[T: Trait]` mới parse, chưa enforce; `.vish` `$x`/`$env.NAME` là VS1.

## 6. Kế tiếp

- Trước 10:00 Thứ Hai 2026-12-14 JST: chạy lại bộ ba cổng trên HEAD cuối; nếu có lát mới tạo
  báo cáo vòng kế tiếp.
