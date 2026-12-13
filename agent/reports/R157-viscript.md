<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R157 — Báo cáo ViScript (ST-795..804: nội suy escape lồng, đa ngữ, parity sem+conformance)

- **Round:** R157 (nối R156; `VD-829`..`VD-838`)
- **HEAD:** `0fdee20d` (`git rev-parse --short HEAD` — báo cáo không ghim HEAD hiện tại)
- **Ngày:** 2026-12-13
- **Phạm vi:** ổn định nội suy (escape đơn/lồng), `[diagnostics] lang` cho `explain`, thông điệp
  `cap`/HOF/`.vish`, test `fmt` cho nội suy, fixture range kiểu + mở, **vá decode sentinel
  `u32::MAX`**, mở rộng parity sang `test/conformance`; bảng tra list/map/math.
  Không đổi `VBC1`/`Value`/API-STD.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-STD = 419/27`;
  `API-CODES = 57`; 1 dependency ngoài (`regex-lite`); R8 = 37/40.

## 1. Việc đã xong

| Task | Nội dung | Bằng chứng |
|---|---|---|
| **ST-795** | Nội suy escape `\"…\"` trong `{…}` | `st795_noi_suy_chuoi_escape_trong_ngoac` |
| **ST-796** | `vis explain` đọc `[diagnostics] lang`; CLI > env > tệp > `vi` | `explain_doc_toml_lang` |
| **ST-797** | Escape **lồng**: đếm cụm backslash; lowerer chỉ giải escape mức ngoài | `st797_noi_suy_escape_long` |
| **ST-798** | `$x`/`$env.NAME` nêu đường thay thế (vẫn `VS0604`) | `vish_env_va_bien_phien_goi_y_vs1` |
| **ST-799** | `cap … (read)` nói rõ `read` là mặc định | `cap_quyen_read_va_la_co_goi_y` |
| **ST-800** | HOF lệnh thiếu đối số ở biểu thức ⇒ `VS0401` tại `check` | `check_hof_lenh_thieu_doi_so_do` |
| **ST-801** | `bin/vis-parity-sem` — parity toàn bộ `test/sem` | 514 ca, 0 lệch |
| **ST-802** | `fmt` byte-identical + idempotent cho nội suy lồng/escape lồng | `fmt_giu_noi_suy_chuoi_long_va_escape_long` |
| **ST-803** | `decode` chấp sentinel `u32::MAX` của `18..`; 2 fixture range kiểu + mở; test đích | `range_mo_sentinel_qua_encode_decode`; `bytecode_it` 110/110 |
| **ST-804** | `vis-parity-sem --with-conformance`: phủ thêm 562 ca conformance | **1074 ca, 0 lệch** |

Tài liệu: bảng tra **54 hàm `std.list`**, **`std.map`**, **44 hàm `std.math`**; nội suy đầy đủ
trong `xu-ly-chuoi.md` §6; parity trong `xu-ly-kiem-thu.md` §8; Phụ lục B (`time.now()` là ký
hiệu thiết kế); `CHANGELOG.md`, `bin/README.md`, `ROADMAP.md`.

## 2. Bất biến & phạm vi

Không đổi `VBC1 VERSION = 2`, `Value` 32 B, `API-STD = 419/27`, `API-CODES = 57`, schema JSON
diagnostics hay ABI plugin. ST-803 chỉ nới `decode` đúng ngữ nghĩa sentinel đã có trong
`verify.rs`/VM; ST-804 chỉ mở rộng công cụ kiểm thử.

## 3. Đối chiếu audit langA/langB

Các mục audit còn treo đã xanh: `fmt +=`/normalize-space, comment dedent, range pattern
`char/str/float/percent/duration`, open range `18..`, lambda trả record, `use .util`, BOM,
`..rest`, `spawn 1`, `1_0pct`, `{if …}`, `\"…\"` và escape lồng. ST-803 phát hiện thêm lỗi
`decode` open-range khi đưa fixture vào roundtrip toàn bộ và đã vá.

## 4. Cổng và kiểm chứng

- `./vis-dev gate --fast`: **PASS**; `vi-du-smoke 256/256`.
- `VIS_DIFF_N=100000` × 3 seed (`3523158054`, `20261213`, `42424242`): **lech=0** cả ba.
- `./bin/vis-parity-sem --jobs 8`: **514 ca, 0 lệch**; `--with-conformance`: **1074 ca, 0 lệch**.
- `vis fmt --check --stat test vi-du`: **1135 tệp, 0 cần sửa**.
- `doc-python-smoke`: **331 khối OK, 2 skip**; `vis-docs-check`: OK.
- `test/report/check_report.py --all`: PASS (154 báo cáo, 1339 hàng QUEUE phủ đủ).

## 5. Ghi nợ (không chặn)

- `message`/trap runtime vẫn tiếng Việt có chủ đích (chờ `MsgId`); `cause`/`fix` và `explain`
  đã cấu hình được qua `--lang`/`VIS_LANG`/`[diagnostics] lang`.
- Generic bound `[T: Trait]` mới parse, chưa enforce; `.vish` `$x`/`$env.NAME` là VS1.

## 6. Kế tiếp

- Trước 10:00 Thứ Hai 2026-12-14 JST: chạy lại `gate --fast` + `vis-diff 100k` +
  `vis-parity-sem` trên HEAD cuối; nếu có lát mới tạo báo cáo vòng kế tiếp.
- Tiếp tục bảng tra/tài liệu khi có nhu cầu thực tế; giữ ưu tiên ổn định ngôn ngữ.
