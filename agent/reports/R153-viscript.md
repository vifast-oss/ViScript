<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R153 — Báo cáo ViScript (ST-785..794: đa ngữ cấu hình, thư viện, chẩn đoán)

- **Round:** R153 (nối R152; `VD-819`..`VD-828`)
- **HEAD:** `c25eac75` (`git rev-parse --short HEAD` — báo cáo không ghim HEAD hiện tại)
- **Ngày:** 2026-12-13
- **Phạm vi:** tiếp tục **ổn định ngôn ngữ** (audit A/B), mở **cấu hình ngôn ngữ chẩn đoán**,
  thêm 2 hàm thư viện chuẩn, siết chẩn đoán Python-ism; **không** đổi `VBC1`/`Value`.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-STD = 419/27`;
  `API-CODES = 57`; 1 dependency ngoài (`regex-lite`); R8 = 37/40.

## 1. Việc đã xong

| Task | Nội dung | Bằng chứng |
|---|---|---|
| **ST-785** | `VIS_LANG` là mặc định `cause`/`fix` của `vis check --json --with-help`; `--lang` thắng env; `message`/`vis run` không đổi | `cli_it::check_with_help_vis_lang_env_va_co_flag` |
| **ST-786** | Nội suy: `}` trong literal chuỗi lồng (`{f("a}b")}`); `{if true: 1 else: 2}` không bị `:spec`; `{x:.2}` giữ nguyên | `st786_noi_suy_*` (hai engine) |
| **ST-787** | `vis explain --long` phủ **57/57 mã × vi/en/ja**; unit test đếm động theo `all_codes()` | `explain_long_phu_du_57_ma`, `vis-diag::long_help_*` |
| **ST-788** | `..rest` ⇒ `VS0201` kèm gợi ý `...rest`; `spawn 1` báo đúng luật `spawn f(…)` | `st788_*` |
| **ST-789** | `recv?.show()` parity interp ≡ VM; `json.encode` nghiêm trả `Err` cho `chan`/`stream`/`task` (`cap` vẫn `null`) | `st789_*`, `security_it::cap_khong_lo` |
| **ST-790** | `float.nan`/`float.inf` chạy hai engine; literal tràn `1e999` ⇒ `VS0104` tĩnh; migrate fixture | `st790_*`, golden `float-inf-nan` |
| **ST-791** | `int`/`float` là builtin cả hai engine; `int.xyz`/`str.xyz` ⇒ `VS0405`; sugar `str.upper(…)` vẫn chạy | `st791_*` |
| **ST-792** | `vis.toml` nhận `[diagnostics] lang`; thứ tự `--lang` > `VIS_LANG` > `vis.toml` > `vi` | `check_with_help_vis_toml_lang`, `vis_toml_diagnostics_lang` |
| **ST-793** | `API-STD 417→419`: `list.min_max` (`tuple[T,T]?`, rỗng `None`) + `map.values_sorted` (theo khoá) | `st793_min_max_values_sorted_parity`, `api_std_khop_code` |
| **ST-794** | `if 50% > 0` ⇒ `VS0202` + `50pct`; `from … import …` ⇒ gợi ý `use std.<module>` | `syntax_it::ba_ca_err...`, `goi_y_python...` |

Tài liệu cập nhật: `docs/cli.md`, `docs/chan-doan-da-ngu.md`, `docs/xu-ly-cau-hinh.md`,
`docs/xu-ly-chuoi.md` (§8 chuỗi thô/bytes/path), `docs/xu-ly-so-va-tien.md` (NaN/inf),
`docs/xu-ly-danh-sach.md` (`min_max`/`values_sorted`), `docs/thu-vien-chuan.md`,
`docs/SPEC.md` (Phụ lục B, `vis.toml`, `p"…"`, bound), `docs/SPEC-lex.md` (PATH/FLOAT/spec).

## 2. Bất biến & phạm vi

Không đổi `VBC1 VERSION = 2`, `Value` 32 B, API cũ (chỉ append `list.min_max`/`map.values_sorted`),
schema JSON diagnostics, hay `API-CODES = 57`. `API-STD` 417 → **419**; mọi tài liệu đếm số
được cập nhật đồng bộ (`R11`).

## 3. Đối chiếu audit

Các mục audit A/B còn sống đã đóng: `p"…"`/FLOAT/spec (ST-00), `..rest`, `spawn 1`, `1.2_3`,
`float.nan`/`float.inf`, literal tràn, `int.xyz`, `?.show()`, `json.encode` handle, `50%` trong
so sánh, `from … import`. Các mục VS1/giới hạn được ghi rõ trong SPEC/docs thay vì hứa suông.

## 5. Cổng và kiểm chứng

- `./vis-dev gate --fast`: **PASS** trên `ps`; `vi-du-smoke 256/256`.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: `lech=0` sau ST-790 (seed `3523158054`).
- `vis fmt --check --stat test vi-du`: **1135 tệp, 0 cần sửa**.
- `vis-conformance::api_std_khop_code`, `stdlib_ty`, `stdid_tests`: PASS sau khi API lên 419.
- `test/report/check_report.py --file agent/reports/R153-viscript.json`: PASS.

## 4. Chưa làm / ghi nợ (không chặn)

- Nội suy dạng **escape** `\"…\"` bên trong `{…}` vẫn là nợ (dạng không escape chạy được).
- `.vish`: `$x`/`$env.NAME` là **VS1** (hiện `VS0604`); khai báo phải trước pipeline đầu —
  đã ghi rõ trong SPEC §3.6.
- Ràng buộc generic `[T: Trait]` **mới parse, chưa enforce** (dùng `dyn Trait`).
- `vis run`/`check` `message` vẫn tiếng Việt có chủ đích (chờ `MsgId` + tham số); hiện đã cấu
  hình được ngôn ngữ `cause`/`fix` qua `--lang`/`VIS_LANG`/`[diagnostics] lang`.

## 6. Kế tiếp

- Tiếp tục rà audit còn lại ở mức thấp (escape `\"…\"` trong nội suy, thông điệp `.vish`) và
  bổ sung ví dụ thư viện khi có nhu cầu thực tế.
- Trước 10:00 Thứ Hai 2026-12-14 JST: chạy lại `gate --fast` + `vis-diff 100k` trên HEAD cuối,
  chốt báo cáo và dọn worktree/nhánh theo `VD-288`.
