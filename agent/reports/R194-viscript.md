<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R194: Sóng 0.10-5 — Vá lỗi LSP/REPL/CLI/vish-edit/vis-fmt/loader

- **Round:** R194 (nối R193)
- **Mốc mã:** `922ed918` (`ST-1257`), `4e751901` (`ST-1258`), `42269249` (`ST-1259`), `40f371a5` (`ST-1260`), `bce02884` + `7e8bc473` (`ST-1261`), `be4d178b` (`ST-1262`); **sổ:** `278f9889` (`[ST-00]` 0.10-5, VD-935, QUEUE 1660)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1257`..`ST-1262` **DONE**; `0.10-5` DONE; `blocked: []`. Không đổi API/ABI/VBC1/SPEC; không thêm dep; 0 unsafe; mặc định `vi` byte-identical; không bump/tag/push.

## 1. Bối cảnh

Audit đọc-only `ses_d7a435aa4ffdj14MxsNV31TESR` (CLI/LSP/vish-edit/vis-fmt/vis-loader) tìm thấy các lỗi
an toàn có thể tái hiện: rename/references/highlight cục bộ LSP chạm nhầm trường sau `.` (`p.x`),
`prepareRename` nhận cả chữ trong chuỗi/chú thích; REPL coi mọi `VS0101`/`VS0108` là chuỗi ba nháy đang
chờ nên nuốt dòng sau; scaffold CLI còn tiếng Việt khi `--lang=en`; PowerShell chưa chặn sau `--`;
vish-edit có lỗi cờ `cmd`, path gốc `/`, byte sau ESC; `vis-fmt --normalize-space` để khoảng sau `set{`;
`LoiMau::moi` có thể rỗng; LSP hover/codeLens chưa theo locale; `--lang=<mã>` chưa đồng nhất.

## 2. Kết quả

- **`ST-1257` (`922ed918`)**: thêm `la_truy_cap_thanh_vien` dùng chung trong `dinh_nghia.rs`, áp cho
  rename/references/documentHighlight phạm vi cục bộ; `prepareRename` kiểm token `Kind::Ident` từ lexer
  theo mode tệp. Test `lsp_v2::st1257_rename_references_khong_cham_truong_thanh_vien`,
  `lsp_extra::st1257_prepare_rename_chuoi_va_chu_thich_null`, `st1257_highlight_khong_cham_truong_thanh_vien`.
- **`ST-1258` (`4e751901`)**: REPL chỉ coi `VS0101`/`VS0108` là chuỗi ba nháy đang chờ khi văn bản tại
  `span.start` bắt đầu bằng `"""` hoặc `r"""`; test `st1258_repl_chuoi_mot_dong_ho_khong_treo` (cả
  `VS0101` và `VS0108`) + `st824_*` PASS.
- **`ST-1259` (`42269249`)**: footer parse `vis doc`, thông báo `vis bundle` khi còn lỗi, dòng dry-run/
  áp dụng/TAP của `vis check --fix --dry-run` dịch theo `lang` 5 ngữ (mặc định `vi` byte-identical);
  PowerShell completion thêm `$afterDashDash` trả rỗng sau `--` (như bash). Test assertions trong
  `cli_it` PASS.
- **`ST-1260` (`40f371a5`)**: vish-edit chỉ gợi ý cờ `cmd` khi đã qua tên lệnh (có khoảng trắng) hoặc
  từ bắt đầu bằng `-`; path tuyệt đối gốc `/` quét `/` và giữ tiền tố `/`; `KeyReader` nội bộ giữ byte
  sau ESC không phải CSI cho lần đọc sau (run.rs dùng nó; `read_key` giữ chữ ký); `vis-fmt` xử lý
  `Kind::SetLbrace` khi `--normalize-space`; `LoiMau::moi` fallback mẫu catalog rồi khoá. Test
  `st1260_*` (unit `vish-edit`/`vis-fmt`/`vis-loader` + `completion_job`) PASS.
- **`ST-1261` (`bce02884`, `7e8bc473`)**: LSP truyền `host.lang()` vào hover/codeLens; nhãn trường/
  phương thức/biến thể/từ khoá/phương thức lõi và tiêu đề `Chạy test …` dịch 5 ngữ theo locale
  `initialize`; mặc định `vi` giữ nguyên. Test `st1261_codelens_tieu_de_theo_locale`,
  `st1261_hover_nhan_theo_locale` PASS; toàn bộ `lsp_it` 229/229 PASS. Commit sau sửa clippy
  `useless_format` trong test.
- **`ST-1262` (`be4d178b`)**: thêm nhánh `--lang=<mã>` cho `check`/`run`/`doc`/`bundle`/`test`/`bench`,
  giữ lỗi rỗng/không hợp lệ và precedence cũ; test `st1262_lang_dang_bang_gia_tri` PASS.
- **Sổ & tài liệu:** `VD-935` (924 mục), `DECISIONS-INDEX` regenerate, `QUEUE` 1660 hàng (cuối
  `ST-1262`), `ACTIVE`/`STATE`/`ROADMAP` cập nhật; `docs/chan-doan-da-ngu.md` + `docs/han-che-ngon-ngu.md`
  ghi hành vi nhãn LSP 5 ngữ; journal `2026-12-18-0.10-5-lsp-repl-editor.md`.

## 3. Bằng chứng cổng

- `./vis-dev gate --fast`: **PASS** (log `/home/ps/vislogs/gate-st1257-wave.log`, sha256 `5442df1f…`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **PASS** `lech=0` (100000 chương trình, chạy 94611, giây 80.3;
  log `/home/ps/vislogs/visdiff-st1257.log`, sha256 `948cd13f…`).
- `cargo test -p vis-lsp --test lsp_it`: **229/229 PASS**; `cargo test -p vis-cli --test cli_it` các
  nhóm `lang`/`st1262`/`completion_ba_shell*`/`st1258*`/`st824*` PASS; các test đích `st1260_*`,
  `vish-edit` unit, `vis-fmt` unit, `vis-loader` unit PASS.
- `vis-state-check`, `vis-docs-check`, `web-sync-check`, `test/report/check_report.py --all`: OK/PASS
  sau khi thêm R194.

## 4. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo mới, `Value 32B`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`, `API-STD 461/29`,
`API-CODES 59`, R8 `37/40`, max `src/` 848 dòng, `1660` hàng QUEUE (cuối `ST-1262`),
`VD-01..VD-935` (924 mục), tag `v0.9.0` giữ nguyên local (không retag, không bump/tag `0.10.0`, không
push). Báo cáo `R194-viscript.{md,json}` + license, journal `2026-12-18-0.10-5-lsp-repl-editor.md`.

## 5. Bước kế & chờ A0

- **Chờ A0:** `docs/SPEC.md:1387` (`hiện hành v0.8.0`) và `:1435` (`20 phương thức lõi`).
- **Tiếp theo:** tiếp tục rà soát an toàn tiền-1.0; 3-OS native/soak và ký phát hành khi được duyệt push;
  không bump/tag `0.10.0`/`1.0.0` khi chưa được duyệt.

## 6. Subagent & ghi chú

- Audit nguồn: `ses_d7a435aa4ffdj14MxsNV31TESR` (CLI/LSP/vish-edit/vis-fmt/vis-loader) — đã chuyển thành
  `ST-1257`..`ST-1262`.
- Review sóng `0.10-5`: `ses_d7a28ab5bffeAy9nMDw2SbrEeF` (đang chạy khi chốt R194; bổ sung nếu có phát hiện).
- Audit tooling `ses_d7a435aa4ffeOGETt6yh0eEnjX` (`vis-pkg`/`vis-up`/scripts) đang chạy; kết quả ghi vào sóng kế.
