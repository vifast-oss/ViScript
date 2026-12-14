<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R163 — Đa ngữ 5 ngôn ngữ: chẩn đoán zh/ko, web/README/docs, máy chủ ViScript + tách bạch i18n (`ST-836..838`)

- **Round:** R163 (nối R162; `v0.5.0` vẫn là Latest 2026-12-13)
- **HEAD nền:** `c5a76e24 [ST-838]`; sổ này là commit `[ST-00]` kế tiếp
- **Ngày:** 2026-12-14
- **Trạng thái:** `ST-836..838` DONE; web 5 ngữ (`/`, `/en/`, `/ja/`, `/zh/`, `/ko/`) build + kiểm trình duyệt thật; chờ deploy `jp`

## 1. Các lát đã xong

| Task | Commit | Nội dung | Kiểm chứng |
|---|---|---|---|
| ST-836 | `9ea09e92`, `a4d85ae4`, `fbf4abd5` | `Lang::Zh`/`Lang::Ko`: 57 mã có `message_zh`/`message_ko`, 12 mẫu `MsgId` dịch đủ; `explain --lang all` in 5 khối; `--lang zh\|ko` trên `check`/`run`; hậu-kiểm gọn `long_help` (zh/ko dùng bản EN, `explain.rs` 1145→978 dòng) và help `vis explain`/`vis-wasm-run` đủ 5 ngữ | `cargo test -p vis-diag` 16+12 PASS; `cli_it explain` 33 PASS; `security_it st83_no_nho` 6 PASS; kiểm thật `--lang zh` → `类型不匹配`, `--lang ko` → `타입 불일치` |
| ST-837 | `c50eeace` | Web `/zh/` `/ko/` trọn bộ, `docs/zh/` `docs/ko/`, `README.zh.md` `README.ko.md`; thanh 5 ngôn ngữ; sitemap 19+12 URL; nginx `location` từng ngữ | 11/11 khối `vis check` mỗi README; deploy sống 200 cả 5 ngữ |
| ST-838 | `2753e0d7`, `bcacf1fb`, `784dbab3`, `6ee51ed5`, `c5a76e24` | Máy chủ web ViScript + SQLite theo portal ViFastOs (hits, hash visitor/ngày, lọc bot, `/login` HMAC, `/admin`, CSV, WASM `b64:`); đoán ngôn ngữ IP > trình duyệt > `vi`; tách `web/i18n/<lang>.js` (61 khóa/tệp) + `i18n.js` chỉ là bộ nạp; cổng build chặn lệch khóa/`%s`, văn xuôi Anh, `<title>`/meta/thuộc tính/nút chưa dịch; dịch trọn ZH/KO index+playground+4 guide; sửa `lang-detect` ánh xạ slug guide 2 chiều, `nav` zh/ko, REPL dùng chung `__pgLang`, worker trả mã lỗi; máy chủ ánh xạ slug; bỏ liên kết mini-game (chỉ có bản VI) khỏi 24 trang dịch (`ff59ca30`) | `vis-web-build --apply` PASS; `gate --fast` PASS; agent-browser: banner ZH→EN đúng `/en/guide/getting-started.html`, VI guide→EN đúng slug, mini-game không redirect, IP KR→`/ko/`, cookie `vis-lang=vi` thắng IP; WASM trên KO ra `타입 불일치`, đổi ô chẩn đoán sang ZH ra `类型不匹配` |

## 2. Kiến trúc đa ngôn ngữ (tách bạch)

- `web/i18n/vi.js`, `en.js`, `ja.js`, `zh.js`, `ko.js`: **mỗi ngôn ngữ một tệp**, cùng 61 khóa; sửa chuỗi ngôn ngữ nào chỉ mở đúng tệp đó.
- `web/i18n.js`: bộ nạp duy nhất (`LANGS`, `pageLang()`, `t()`, `tf()`), thiếu khóa rơi về `vi` rồi về chính khóa.
- Trang tĩnh dịch tay 100% (không còn `data-i18n` chết); `guide/tra-cuu.js` dùng `tf()` cho bộ đếm hàm/module nên không còn “hàm” trên trang ZH.
- Cổng build là nguồn chặn hồi quy: 5 tệp đủ, parity khóa, số `%s`, trang ja/zh/ko không còn câu tiếng Việt, không còn nhãn/thuộc tính tiếng Anh, `<title>`/meta description phải đúng hệ chữ đích, và câu tiếng Anh lẫn trong dòng có chữ Hán vẫn bị bắt.

## 3. Đối chiếu độc lập (fleet đọc-only, `VD-511`)

Bốn báo cáo tại `/tmp/opencode/audit-fleet/`:

- **Parity i18n (SubQ):** 5×59 khóa cùng tập/thứ tự, 0 lệch `%s`, zh/ko không nhiễm chữ Việt.
- **Wiring trang (Muse):** phát hiện `app.js` chặn zh/ko, `nav.js` thiếu nhãn, `repl.js` lấy ngôn ngữ sai, `lang-detect` gây 404 guide, worker rò tiếng Việt — **đã vá toàn bộ** trong `c5a76e24`.
- **Drift EN↔JA/ZH/KO (SubQ):** chỉ ra ZH/KO còn nửa trang tiếng Anh — **đã dịch trọn** và cổng build nay bắt được lớp lỗi này.
- **Cấu trúc docs (Muse):** chuẩn hoá thanh chuyển ngữ 5 ngữ ở README + docs VI, quick-start trỏ đúng bản ngữ, sửa link “Tiếng Việt” của tour/stdlib-overview.

## 4. Bất biến giữ nguyên

`VBC1 = 2`, `Value` 32 B, `API-STD = 419/27`, `API-CODES = 57`, 0 `unsafe`,
1 dep ngoài `regex-lite`, R8 ≤ 40, `doc-examples BLOCK_COUNT = 31` (không thêm
tài liệu có khối `vis` mới), CSP web giữ nguyên (`script-src 'self'
'wasm-unsafe-eval'`, không inline script/style/handlers). R1 mềm: còn đúng 1 tệp
`src/` > 1000 dòng là `crates/vis-vm/src/vm/fast_exec.rs` 1130.

## 5. Nợ còn

- `long_help` cho zh/ko hiện dùng nguyên văn bản EN (nhãn `原因`/`修复`, `원인`/`수정` đã đúng) — cần bản dịch dài riêng khi có ngân sách.
- `docs/tour.md` tiếng Việt chưa có (bản dịch tour đang trỏ “Tài liệu” về `docs/README.md`) vì thêm tệp sẽ vượt trần `BLOCK_COUNT = 31`.
- jp/Traefik chưa phát header nước ⇒ `vis-country-lang` rỗng trên production; trình duyệt làm dự phòng, IP chỉ kích hoạt khi edge đặt header.
- Deploy `jp` và kiểm sống 5 ngữ + `set-cookie` thuộc vận hành phát hành.

## 6. Cổng nghiệm thu

- `./vis-dev gate --fast` PASS (R1..R11, fmt, clippy, self-test, build, doc-examples, `vi-du-smoke` 256/256).
- `./bin/vis-web-build --apply` PASS: 5 ngữ × 61 khóa, link nội bộ dist đạt, `node --check` mọi JS, wasm gzip-9 **1.677.484 B** ≤ 2.097.152 B.
- `./bin/vis-docs-check` OK **967 liên kết / 152 tệp**; `doc-examples` OK 31 khối.
- agent-browser 0.45.0 kiểm thật: switcher 5 mục mọi trang, banner chuyển ngữ, redirect IP/cookie, WASM zh/ko, nút chép mã địa phương hoá.

## 7. Ghi chú số hiệu

`ST-836..838` được dùng cho đợt đa ngữ này (theo commit thực tế). Các task
`v0.5.1`/Pha 3 trong `KE-HOACH-PHAT-HANH-VA-TOI-UU.md` cần đánh số lại từ
`ST-839`; `ST-835` (CST quick-fix `VS0402` + guard `visup update`) vẫn để ngỏ.

## 8. Kết luận

Web ViScript nay phủ đủ **5 ngôn ngữ** ở cả trang tĩnh, README, docs lõi và
chẩn đoán; cơ chế i18n tách bạch theo tệp, có cổng máy chặn hồi quy; máy chủ
ViScript + SQLite và quy tắc đoán ngôn ngữ IP > trình duyệt đã chạy thật. Việc
còn lại là deploy `jp` và dịch dài zh/ko.
