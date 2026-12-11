<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R133 — Báo cáo ViScript (Sóng ST-518: thư viện thường dùng + tài liệu + chẩn đoán đa ngữ)

- **Round:** R133
- **HEAD:** `ecd18000` (tip mã/docs trước báo cáo; sóng mở ở `6218724f`)
- **Ngày:** 2026-12-12
- **Phạm vi:** ST-518a (`str.slice`/`list.slice`, API-STD 318→320), ST-518b (8 ví dụ +
  mục lục + smoke), ST-518c (`docs/thu-vien-chuan.md`), ST-518d
  (`docs/chan-doan-da-ngu.md` + kết luận chưa mở `VIS_LANG`).
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  1 dependency ngoài duy nhất `regex-lite`; tag/release giữ **PAUSED** (`v0.4.0` vẫn Latest).

## 1. Tóm tắt

Sóng ST-518 trả lời ba hướng chủ dự án giao: **thêm thư viện thường dùng**, **thêm tài liệu
sử dụng chi tiết**, và **câu hỏi ngôn ngữ lỗi**. Kết quả gọn:

- **Thư viện**: thêm `std.str.slice(s, start, end)` và `std.list.slice(xs, start, end)`.
  Nửa mở `[start, end)`, chỉ số âm tính từ cuối, clamp `0..=len`, `start >= end` ⇒ rỗng,
  **không trap**. `str.slice` đếm **scalar Unicode** (khớp `char_count`/`char_at`);
  `list.slice` đếm phần tử. Đồng bộ chính sách với `bytes.slice` đã có; **khác có chủ đích**
  với `list.take/drop` (trap khi `n < 0`). API-STD **318 → 320**, vẫn 26 module.
- **Ví dụ**: 8 chương trình mới trong `vi-du/` (đường dẫn, chuỗi, JSON patch, CSV, URL,
  thời gian UTC, bytes/SHA-256/base64, thống kê) + `vi-du/README.md` mục lục theo tác vụ.
  `test/vi-du-smoke.sh` tăng từ 94 lên **126 case**, chạy interp ≡ VM.
- **Tài liệu**: `docs/thu-vien-chuan.md` hướng dẫn 26 module theo tác vụ, quy ước
  `Result`/`Option`/trap, bảng lỗi thường gặp, trỏ 8 ví dụ chạy thật; nối từ
  `docs/README.md` + `docs/getting-started.md`.
- **Ngôn ngữ lỗi**: kết luận **chưa nên** thêm `VIS_LANG` nửa vời. 57 mã đã có vi/en/ja
  nhưng 290 điểm `self.diag(...)` vẫn ghép câu tiếng Việt tại chỗ; cần cấu trúc hoá
  `code + tham số` (3 pha, ước 6–10 ngày) trước khi mở cấu hình. Ghi tại
  `docs/chan-doan-da-ngu.md` và `VD-611`.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `ecd18000` (fmt, clippy, R1..R10, DAG, docs, L0, smoke 126/126) |
| `gate --fast` trên `psvn` | **PASS** tại `ecd18000`; smoke **126/126**, 0 fail; `git pull --ff-only` sạch |
| `vis-diff` 100000 | **lech=0**, seed `3523158054`, 68–69 s; bộ nhanh 2000 seed `20261115` cũng `lech=0` |
| `test/std` | **76 ca** (thêm `str_slice.vis`, `list_slice.vis`); `stdlib_it` **345 passed** |
| `types_it` / API freeze | **221 passed**; `lib_api_it` 3/3; `agent/API-STD.txt` regen đúng 320 dòng API |
| `vi-du-smoke` | **126/126 PASS** (63 case × 2 engine) |
| Tài liệu | `vis-docs-check` OK (202 liên kết / 56 tệp); `doc-examples` OK (31 khối) |
| Bất biến | 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; R8=37/40; R1 max 1465 dòng |

## 3. Việc đã xong theo lát

### 3.1 ST-518a — `str.slice` / `list.slice` (API 318→320)

- `registry.rs` thêm hai hàng; `stdlib.rs` route hai `StdId` mới vào nhóm `str`/`list`.
- `dispatch/str.rs`: cắt theo `chars()`; `dispatch/list.rs`: cắt slice phần tử; dùng chung
  `helper::chuan_hoa_chi_so` (âm từ cuối, clamp) — `dispatch/bytes.rs` chuyển sang helper
  này, xoá bản sao.
- Sửa lỗi biên 32-bit: nhánh dương so `i >= len as i64` trước khi cast, không truncate
  chỉ số `i64::MAX`.
- Test `test/std/str_slice.vis` + `list_slice.vis` phủ: cơ bản, âm, clamp, `start >= end`,
  rỗng, `i64::MIN/MAX`, Unicode nhiều scalar. Test đếm `test/std` 74→76 và
  `stdlib_ty` 318→320 đã cập nhật kèm lý do.
- Docs: `SPEC.md` §8.3, `COMPATIBILITY.md` (ghi rõ 320 là main sau v0.4.0, release PAUSED),
  `CHEAT-SHEET` §9, `README.md`, `CHANGELOG.md` mục “Chưa phát hành”.

### 3.2 ST-518b — 8 ví dụ thư viện + mục lục + smoke

- `vi-du/duong-dan.vis`, `chuoi-bao-cao.vis`, `json-sua.vis`, `csv-tong-hop.vis`,
  `url-truy-van.vis`, `thoi-gian.vis`, `bytes-bam.vis`, `thong-ke.vis` — mỗi tệp có SPDX,
  chạy được không cần host, kết quả tất định.
- `vi-du/README.md` mục lục 6 nhóm + ghi chú thêm ví dụ; `README.md` trỏ mục lục.
- `test/vi-du-smoke.sh`: 16 case mới cho 8 ví dụ (×2 engine); sửa mẫu `duong-dan` để không
  phụ thuộc dấu phân cách `/` hay `\` sau khi psvn báo 2 fail.

### 3.3 ST-518c — `docs/thu-vien-chuan.md`

- Bức tranh 26 module/320 hàm, quy ước `use`/method sugar/host-cap, phân biệt
  `Result`-`Option`-trap.
- 8 nhóm tác vụ kèm snippet: chuỗi/Unicode, list/map/set, JSON/TOML/CSV/INI, tệp/đường
  dẫn, thời gian UTC, URL/regex/semver, bytes/băm/base64, args/log/proc.
- Bảng 10 công thức, bảng 8 lỗi thường gặp, mục tra cứu chữ ký.

### 3.4 ST-518d — `docs/chan-doan-da-ngu.md`

- Số liệu tái lập: 57 mã đủ vi/en/ja; 290 `.diag(` trong `vis-types`; 20 literal
  `Diagnostic {` toàn workspace (11 ở syntax/types/loader); 271 chỗ nhắc mã.
- Ba cách “nhanh” bị loại (dịch chuỗi, `VIS_LANG` chỉ đổi nhãn, dịch tay 290 điểm).
- Lộ trình 3 pha: cấu trúc `MsgId` + tham số → dịch nhóm `VS04xx`/`VS03xx` → mới mở
  `VIS_LANG`/`vis.toml [diagnostics]`; ước 6–10 ngày.

## 4. Sổ nợ

- **Không đổi**: **250 = 11 mở / 234 đóng / 0 VS3 / 4 không làm / 1 điều hướng**.
- Sóng này **không** đóng nợ nào; chỉ thêm API + docs + ví dụ. Các nợ hẹp #245/#248/#249/
  #250 giữ nguyên trạng thái từ R132.
- Việc mới ghi nhận, **chưa mở nợ**: i18n chẩn đoán cần `VD` riêng khi chủ dự án muốn;
  `json.decode_lines`, `regex.escape` là ứng viên sóng sau (SubQ đề xuất, chưa chốt).

## 5. Bất biến và quy trình

- 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  `API-STD = 320` trên `main` (bản phát hành v0.4.0 vẫn 318); 1 dependency ngoài.
- Mỗi lát: `./vis-dev gate --fast` trên `ps`; `vis-diff` 100000 `lech=0` khi chạm
  compiler/runtime/VM; gate `psvn` trước khi chốt sóng. Cây sạch, không tiến trình nền.
- Commit `[ST-00]` (VD/QUEUE) tách khỏi `[ST-518x]`; thông điệp tiếng Việt có dấu.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới. Điều kiện mở lại
  Pha Phát hành (`VD-288`) vẫn cần clippy `--all-targets -D warnings` 3 OS + smoke soak
  1 chu kỳ 3 OS trước khi đóng băng mốc.
- **Tiếp theo gợi ý**:
  1. Soát 3 pha i18n với chủ dự án; nếu duyệt, mở sóng riêng với golden byte trước/sau.
  2. Cân nhắc `json.decode_lines` / `regex.escape` (sóng sau, cần `VD` mới vì API đóng băng).
  3. Tiếp tục nợ hẹp #245/#248/#249/#250 nếu ưu tiên soundness hơn thư viện.
