<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R127 — Báo cáo ViScript (Web mini-game + REPL · ví dụ nâng cao 19 bài · sửa lỗi build macOS)

- **Round:** R127
- **HEAD:** `48f577ea`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-508a..b`, `ST-509a..b`, `ST-510a` trên `plan/web-mini-game`
  (đã merge `--ff-only` vào `main` tại `48f577ea`, xoá nhánh, đồng bộ `psvn`).
- API-STD giữ **317**/26, `API-CODES` giữ 57; wasm web giữ sha `095aadbd…`.

## 1. Tóm tắt

- **Mini-game mê cung (VD-592):** nhân vật đi theo `cac_buoc` trong mã ViScript,
  chương trình in khung `frame:<buoc>:<diem>` + lưới + dòng cuối
  `end:<THANG|CHUAXONG>:` (chạm đích là thắng, xu tính điểm, host chỉ tin `end:`),
  canvas phát lại 350 ms/khung, D-pad cảm ứng và phím mũi tên/WASD chèn bước vào
  mã, xem trước mô phỏng JS gắn nhãn và tự tắt khi sửa ngoài `cac_buoc`. Ba nhiệm vụ:
  thu xu đầu tiên, về đích, đâm tường phải đứng yên.
- **Tách sân chơi:** khối sân chơi đầy đủ chuyển sang `web/playground.html` (chỉ nạp
  `app.js`), trang chủ giữ hero với widget mẫu chạy nhanh; deep-link
  `?lesson=` và mọi nav trỏ trang mới.
- **REPL web:** tích luỹ như `vis repl` native (committed + ứng viên chạy lại toàn
  bộ bằng VM, diff stdout, lỗi không chốt và giữ nguyên văn trong ô nhập), gom khối
  tối thiểu, lệnh `:help/:reset/:quit`, nút Gửi/Xoá phiên cho mobile.
- **Bỏ lặp và tiện ích:** tour bỏ 12 khối mã tĩnh trùng phía trên widget, widget bỏ
  nút Chạy lớn (chỉ còn ▶ trong khung mã), nút Sao chép cho mọi khối mã tĩnh và
  widget, số hàng đồng bộ cho mọi ô mã (widget, REPL, khối tĩnh nhiều dòng),
  gạch dài chỉ còn ở tiêu đề, focus ô nhập không đóng khung, nút chạm tối thiểu 44px.
- **Trang chủ:** thêm mục “Gom ưu điểm của những ngôn ngữ bạn đã quen” (Python/Rust/Go/
  JavaScript) và ba thẻ đặc điểm mới thành lưới 3×3 (type+impl thay hướng đối tượng,
  không null ngầm, kênh chan/async), icon GitHub ở header, trau chuốt CSS (gradient
  nền giấy, thẻ nhấc khi rê chuột, nút chính có chiều sâu, tiêu đề có gạch accent).
- **Ví dụ nâng cao (VD-593):** tour 12 → 19 bài. Thêm Bài 3 đặt tên tiếng Việt có dấu
  (chạy thật cả dạng NFC lẫn NFD), bản ghi + `with`, Result + `?`, enum/match có guard,
  closure/set, async/await + spawn, trait + `impl` (kèm ghi chú `list[dyn Hien]` bị trap
  `VS0501` nên bài không dùng). Smoke cổng tăng 78 → 92 lượt.
- **Fix macOS (ST-510a):** ép `st_mode as u32` trong `ds_muc_chi_tiet` để build được trên
  cả Linux (u32) lẫn macOS (u16); đã nghiệm thu build + gate trên `mps` (xem VD-594).

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| E2 trên `web/dist` mới (harness CDP, VM) | **19/19** ở `playground.html?lesson=` |
| `test/vi-du-smoke.sh` cục bộ | **92/92 PASS** (46 ca × 2 engine) |
| Trình duyệt thật (agent-browser, cục bộ + site sống) | mini-game đủ 3 nhiệm vụ (`end:THANG:2:20`, `end:CHUAXONG:0:2` bản gỡ kiểm tra tường), REPL diff stdout đúng, tour 19 widget, async trên WASM hai lần giống hệt, mobile 390px không tràn ngang sau sửa |
| Build + gate trên `mps` (macOS arm64) | build `vis`/`visup` (net-sig) PASS, `./vis-dev gate --fast` PASS (4429 passed); cross-build x86_64 đạt, smoke qua Rosetta đạt |
| Fuzz scanner highlight | round-trip 12 bài cũ + 800 ca fuzz + ca biên đều nguyên văn; lồng sâu 2000 mức 13 ms không tràn stack sau chốt chặn 80 mức |
| `./vis-dev gate --fast` (`ps`) | PASS (smoke 92/92) |
| `./vis-dev gate --fast` (`psvn`) | PASS 4369/4369 @ `48f577ea` |

## 3. Thay đổi

- Hai commit mã `04888e47` (ST-510a) + `e109b771`/`48f577ea` (ST-508a/ST-509a):
  `web/**` (mini-game, repl, playground.html, highlight scanner, style), `vi-du/`
  thêm 7 tệp, `web/examples.json`, `bin/vis-web-build`, `test/vi-du-smoke.sh`,
  một dòng Rust ở `mo.rs`; sổ VD-592/593/594; `QUEUE` **963**; index **583**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** trên `ps` (smoke 92/92) và `psvn` (4369/4369).
- Conformance giữ nguyên **577/577**; không cần `vis-diff` cho đợt web
  (sửa Rust duy nhất là ép kiểu `st_mode`, không đổi hành vi).

## 5. Kiểm chứng subagent

Fleet song song trong đợt: thiết kế mini-game hai bản độc lập cùng chốt giao thức
`frame:`/`end:` (có trọng tài chéo), hai prototype chơi được ngoài repo, thiết kế
REPL hai bản cùng chốt cơ chế tích luỹ, hai prototype REPL nối WASM thật, audit
highlight bằng ảnh chụp + fuzz 800 ca, review tokenizer (Iceman + Muse), đối chiếu
sổ tay phát hành, rà soát tài liệu và UX/CSS. Các lỗi P1/P2 có bằng chứng (che chữ
của nút nổi, tràn ngang mobile, copy đè chữ, chèn bước thiếu phẩy/sau chú thích,
lịch sử REPL) đều đã sửa ở phiên chính và kiểm chứng lại trên trình duyệt.

## 6. Việc tiếp theo

- **Phát hành v0.3.0 (VD-594/ST-510b):** bump minor, sửa `DEFAULT_DIST` + installer
  một dòng, build asset ba nền tảng từ tag, GitHub Release, E2E cài đặt ba máy,
  deploy web từ tag.
