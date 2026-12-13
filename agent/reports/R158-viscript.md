<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R158 — Báo cáo ViScript (ST-795..805: nội suy UTF-8, đa ngữ, parity sem+conformance)

- **Round:** R158 (nối R157; `VD-829`..`VD-839`)
- **HEAD:** `f2f5ea76` (`git rev-parse --short HEAD` — báo cáo không ghim HEAD hiện tại)
- **Ngày:** 2026-12-13
- **Phạm vi:** ổn định nội suy (escape đơn/lồng + **panic UTF-8** do fuzz bắt), `[diagnostics] lang`
  cho `explain`, chẩn đoán `cap`/HOF/`.vish`, parity sem+conformance, test `fmt`, fixture range,
  vá `decode` sentinel, bảng tra tài liệu. Không đổi `VBC1`/`Value`/API-STD.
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
| **ST-803** | `decode` chấp sentinel `u32::MAX` của `18..`; fixture range kiểu + mở | `range_mo_sentinel_qua_encode_decode` |
| **ST-804** | `vis-parity-sem --with-conformance` | **1074 ca, 0 lệch** |
| **ST-805** | Sửa panic UTF-8 trong `scan_interp` (`m[\"ưa\"]`): escape đã nhảy 2 byte còn rơi xuống `i += len`; thêm `continue` | `st805_noi_suy_chuoi_long_unicode_sau_escape`; fuzz **24.844.675 ca, 0 vi phạm** |

Tài liệu: bảng tra list 54 / map / math 44 / str 61 / path+fs / json 29; bản đồ 27 module (419 hàm);
pattern range; sửa hạn chế ngôn ngữ lỗi thời (`VS0412` JSON, `path.dirname`, `ref(expr)`);
`CONTRIBUTING` thêm sweep compiler/runtime; `CHANGELOG`, `bin/README`, `ROADMAP`.

## 2. Bất biến & phạm vi

Không đổi `VBC1 VERSION = 2`, `Value` 32 B, `API-STD = 419/27`, `API-CODES = 57`, schema JSON
diagnostics hay ABI plugin. ST-803 nới `decode` đúng ngữ nghĩa sentinel có sẵn trong `verify`/VM;
ST-805 chỉ sửa bước nhảy byte trong bộ quét; các lát khác đổi nguồn/khung thông điệp hoặc docs.

## 3. Đối chiếu audit langA/langB + fuzz

Các mục audit còn treo đã xanh: `fmt +=`/normalize-space, comment dedent, range pattern
`char/str/float/percent/duration`, open range `18..`, lambda trả record, `use .util`, BOM,
`..rest`, `spawn 1`, `1_0pct`, `{if …}`, `\"…\"` và escape lồng. Fuzz parser 3 phút (seed
`20261213`) bắt **20 panic** mới ở `scan_interp` với UTF-8 sau escape — đã vá và chạy lại
**24.844.675 ca, 0 vi phạm**.

## 4. Cổng và kiểm chứng

- `./vis-dev gate --fast`: **PASS**; `vi-du-smoke 256/256`.
- `VIS_DIFF_N=100000` × 3 seed (`3523158054`, `20261213`, `42424242`): **lech=0** cả ba.
- `./bin/vis-parity-sem --jobs 8`: **514 ca, 0 lệch**; `--with-conformance`: **1074 ca, 0 lệch**.
- `vis-parse-fuzz --minutes 3`: **24.844.675 ca, 0 vi phạm**; vòng tròn fmt 502 tệp bất động.
- `doc-python-smoke`: **332 khối OK, 2 skip**; `vis-docs-check`: OK.
- `test/report/check_report.py --all`: PASS (155 báo cáo, 1340 hàng QUEUE phủ đủ).

## 5. Ghi nợ (không chặn)

- `message`/trap runtime vẫn tiếng Việt có chủ đích (chờ `MsgId`); `cause`/`fix` và `explain`
  đã cấu hình được qua `--lang`/`VIS_LANG`/`[diagnostics] lang`.
- Generic bound `[T: Trait]` mới parse, chưa enforce; `.vish` `$x`/`$env.NAME` là VS1.

## 6. Kế tiếp

- Trước 10:00 Thứ Hai 2026-12-14 JST: chạy lại `gate --fast` + `vis-diff 100k` +
  `vis-parity-sem` trên HEAD cuối; nếu có lát mới tạo báo cáo vòng kế tiếp.
- Tiếp tục fuzz ngắn định kỳ và bảng tra/tài liệu khi có nhu cầu thực tế.
