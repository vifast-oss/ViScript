<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R165: Web 5 ngữ (`ST-841`, `VD-866`)

- **Round:** R165 (nối R164)
- **HEAD nền:** `706549cb` (`[ST-841]` web)
- **Ngày:** 2026-12-14
- **Trạng thái:** `ST-841` DONE; không tạo tag phát hành mới

## 1. Giao diện web

- Hero tách `.dl-card` vào `.hero-install-full` chiếm trọn một hàng; phần giới thiệu và sân chơi nằm dưới, mobile xếp dọc, không tràn ngang.
- Thêm cờ `🇻🇳`/`🇬🇧`/`🇯🇵`/`🇨🇳`/`🇰🇷` cho thanh chuyển ngữ README, `.lang-switch` và select; giữ nguyên tên tự thân.
- `--font-ui: sans-serif`, bỏ override font Nhật; khối mã vẫn monospace.
- Quét `web/**`: 0 ký tự em dash `—`.

## 2. Chẩn đoán đa ngữ

- `vis_diag::render_chi_tiet`: tiếng Việt trả câu gốc byte-identical; ngôn ngữ khác có `MsgId` thì render, thiếu mẫu thì dùng `code.message(lang)` thay vì rơi về tiếng Việt.
- Thêm `MsgId::IndexOutOfRange`, `MsgId::KeyNotInMap`; `Trap` mang `msg_id`/`args` qua `Trap::dich`.
- Gắn `MsgId::NameNotExist` cho nhánh tên chưa khai báo ở tyck.
- `vis-host-wasm` và `vis run` dùng chung cửa render; worker web gửi mã lỗi `wasmLoadError` + `status`/`url`, frontend dịch qua `workerErrorText`.
- Kiểm thật trên trang ko/ja: `VS0502`, `VS0503`, `VS0301`, `VS0204`, `VS0201`, `VS0101` đều ra đúng ngôn ngữ trang.

## 3. Mini-game 5 ngữ

- Bốn vỏ HTML mới `web/{en,ja,zh,ko}/guide/mini-game.html`; bản VI bổ sung hreflang + lang-switch.
- 46 khóa `mg*` mới trong 5 tệp `web/i18n/*.js` (61 → 108 khóa), gồm mục tiêu nhiệm vụ, HUD, lỗi/tiến trình, nhãn ARIA và chú thích mã mẫu.
- Một `web/mini-game.js` dùng chung; chú thích `STARTER` đổi theo ngữ, phần mã chạy được giữ nguyên từng byte; worker nhận `lang: pageLang()`.
- Bỏ `viOnly` ở `lang-detect.js`; 24 link nav trỏ bản cùng ngữ, bỏ nhãn `(VI)`; sitemap thêm 4 URL.

## 4. Cổng và kiểm chứng

- `./vis-dev gate --fast`: PASS.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: lệch 0.
- `cargo test` cho `vis-diag`, `vis-core`, `vis-runtime`, `vis-types`, `vis-cli`, `vis-host-wasm`: PASS.
- `./bin/vis-web-build --apply`: PASS, 5 ngôn ngữ × 108 khóa, wasm gzip 1.683.166 B.
- Browser 1440/390: NV1 cả 5 ngữ ra `end:CHUAXONG:1:2`; select ngôn ngữ đặt cookie `vis-lang`; không tràn ngang.

## 5. Tồn đọng

- `VS0201` khi thiếu `MsgId` dùng câu sổ mã chung (mất chi tiết expected/got); có thể bổ sung mẫu `MsgId` riêng ở vòng sau.
- `vis check --lang` chưa đi qua `render_chi_tiet`; phạm vi vòng này là web và `vis run`.
- Chú thích mã mẫu trong `STARTER` đã dịch nhưng thân mã vẫn dùng định danh Việt (`cac_buoc`, `len`, …) theo thiết kế ngôn ngữ.

## 6. Kết luận

`ST-841` khép ba việc: giao diện hero theo yêu cầu, chẩn đoán web không còn rơi về tiếng Việt, và mini-game có đủ 5 ngữ. Không đổi ngữ nghĩa ngôn ngữ, bytecode hay API; các cổng bắt buộc đều PASS.
