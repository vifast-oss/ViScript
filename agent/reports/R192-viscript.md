<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R192: Sóng 0.10-3 — Đa ngữ hoá tiêu đề gợi ý sửa CLI/LSP

- **Round:** R192 (nối R191)
- **Mốc mã:** `03e4ef23` (`[ST-1254]` helper + CLI/LSP + test) + `5b01b3c4` (vá 3 lời gọi test nội bộ `check_tests.rs` theo chữ ký `lang`); **sổ/docs:** `db46500d` (`[ST-00]` tài liệu 5 ngữ + VD-933 + QUEUE ST-1254)
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1254` **DONE**; `0.10-3` DONE; không đổi API/ABI/VBC1/SPEC; không bump/tag/push; `blocked: []` (A0-owned SPEC ở §6).

## 1. Bối cảnh

Finding #8 của recon 0.9 (subagent `ses_d7a839bb2ffejZEhxBinjivzrJ`) chỉ ra rằng dù câu chẩn đoán
đã đa ngữ từ ST-825/ST-1242, các **tiêu đề gợi ý sửa** vẫn luôn tiếng Việt: `check --json`
`suggestion.title`, `vis check --fix --dry-run`, quick-fix LSP (`use std`, `cap`, `match`, thay
tên phương thức/trường) và tiêu đề `source.fixAll` chưa theo `--lang`/locale. Sóng `0.10-3` chỉ
chạm lớp trình bày tiêu đề, giữ mặc định `vi` byte-identical.

## 2. Kết quả

- **`ST-1254` (`03e4ef23`)**:
  - Thêm `vis_diag::goi_y::dich_tieu_de_goi_y(title, lang)` (export tại `vis_diag::lib.rs`):
    - `vi` trả nguyên văn tiêu đề gốc;
    - `en/ja/zh/ko` dịch 6 dạng tiêu đề ổn định: `Thêm \`use std/<m>\``, `Thêm <caps> cho
      \`main\``, `Thêm nhánh \`<pat>\` cho \`match\``, `Thêm <n> nhánh còn thiếu cho \`match\``,
      `Thay \`<old>\` bằng \`<new>\``, `Định dạng tài liệu`;
    - tiêu đề lạ không khớp mẫu được giữ nguyên (an toàn khi thêm gợi ý mới).
  - CLI: `xuat_check_json` dịch `suggestion.title` theo `lang`; `check --fix --dry-run` truyền
    `lang` vào `sua_mot_tep` và in tiêu đề đã dịch.
  - LSP: thêm `AnalysisHost::lang()`; `server/run.rs` truyền locale phiên vào
    `code_action::tra_loi`; các quick-fix (`tao_quickfix`, `quickfix_cap`, `quickfix_goi_y`,
    `quickfix_match`) và tiêu đề `source.fixAll` dùng helper; mặc định `vi` giữ nguyên.
  - Test: unit test `goi_y::tests::dich_tieu_de_goi_y_giu_vi_va_dich_4_ngu`;
    `cli_it/check.rs::st1254_json_goi_y_tieu_de_theo_lang` (5 ngữ + dry-run en);
    `lsp_it/lsp_code_action.rs::lsp_code_action_tieu_de_quickfix_theo_locale` (en-US). Toàn bộ
    18 test `lsp_code_action::` PASS.
  - Tài liệu: `docs/chan-doan-da-ngu.md`, `docs/han-che-ngon-ngu.md`, `docs/cli.md` + 4 bản dịch
    ghi rõ tiêu đề gợi ý/quick-fix theo `--lang`/locale (ST-1254).
- **Sổ:** `VD-933` (922 mục), `QUEUE` 1652 hàng (`ST-1254` DONE), `DECISIONS-INDEX` regenerate,
  `ACTIVE`/`STATE`/`ROADMAP` cập nhật; journal `2026-12-18-0.10-3-tieu-de-goi-y-da-ngu.md`.

## 3. Bằng chứng cổng

- `cargo test -p vis-diag --lib goi_y`: **PASS**.
- `cargo test -p vis-cli --test cli_it st1254_json_goi_y_tieu_de_theo_lang`: **PASS**.
- `cargo test -p vis-lsp --test lsp_it lsp_code_action::`: **18/18 PASS**.
- `./vis-dev gate --fast`: **PASS** (log `/home/ps/vislogs/gate-st1254-final.log`, sha256 `e777ffe8…`).
- `bin/vis-state-check`, `bin/vis-docs-check`, `test/web-sync-check.py`, `report-check --all`: OK/PASS.

## 4. Thay đổi hành vi thấy được

Chỉ tiêu đề gợi ý/quick-fix ở `en/ja/zh/ko` đổi sang ngôn ngữ đã chọn; mặc định `vi` giữ
nguyên byte-identical. Không đổi mã chẩn đoán, API, ABI, VBC1, `vis.lock`, `Value`, SPEC hay
schema JSON/LSP (chỉ giá trị chuỗi `title`). Tiêu đề lạ không khớp mẫu giữ nguyên tiếng Việt.

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo ngoài mới, `Value 32B`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`,
`API-STD 461/29`, `API-CODES 59`, R8 `37/40`, max `src/` 848 dòng, `1652` hàng QUEUE (cuối
`ST-1254`), `VD-01..VD-933` (922 mục), tag `v0.9.0` giữ nguyên local (không retag, không
bump/tag `0.10.0`, không push). Báo cáo `R192-viscript.{md,json}` + license, journal
`2026-12-18-0.10-3-tieu-de-goi-y-da-ngu.md`.

## 6. Bước kế & chờ A0

- **Chờ A0:** `docs/SPEC.md:1387` (`hiện hành v0.8.0`) và `:1435` (`20 phương thức lõi`).
- **Tiếp theo:** có thể rà thêm chuỗi UI LSP/CLI chưa đa ngữ ngoài tiêu đề gợi ý; giữ bất biến
  và không bump/tag `0.10.0`/`1.0.0` khi chưa được duyệt.
