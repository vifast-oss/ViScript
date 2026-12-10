<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R126 — Báo cáo ViScript (Web homepage · tô cú pháp đúng lexer · logo header · bỏ chọn engine)

- **Round:** R126
- **HEAD:** `d2b782f0`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-506a..b` + `ST-507a..b` trên `plan/web-play-button` (đã merge
  `--ff-only` vào `main` tại `d2b782f0`, xoá nhánh, đồng bộ `psvn`).
- API-STD giữ **317**/26, `API-CODES` giữ 57; wasm giữ sha `095aadbd…` (0 tệp Rust đổi).

## 1. Tóm tắt

- **Trang chủ mới (VD-591)** theo khuôn site anh em: header wordmark + logo icon +
  nav + nút GitHub → hero hai cột (eyebrow, H1 “Chạy ViScript ngay trong trình
  duyệt — gọn như Python, chặt như Rust.”, lead, 2 nút hành động, facts
  317 hàm/26 module/0 unsafe/12 bài; widget nhúng Bài 1 chạy thật bằng WASM) →
  sân chơi đầy đủ giữ nguyên hợp đồng id trong `<section id="playground">` →
  “Vì sao ViScript” 3 thẻ → lưới 6 thẻ tính năng → tour-strip → cài đặt
  (release-bar v0.2.0 + 3 bước) → hệ sinh thái 5 dự án → footer © ViFast.
- **Nút Chạy trong khung code (VD-590, sửa VD-591):** từ nút nổi tuyệt đối
  (đã đo thật trên Chrome: che ký tự cuối dòng khi cuộn ngang tối đa, kể cả khi
  thử `scroll-padding`) chuyển thành thanh công cụ ngay trong khung editor
  (nhãn “ViScript · .vis” + nút ▶ tròn) ở trang chính lẫn widget nhúng.
- **Logo + favicon:** `<img class="brand-icon">` cạnh wordmark ở header mọi trang;
  favicon/manifest icon ViScript (`web/brand/`) gắn mọi trang từ VD-590.
- **Tô cú pháp viết lại (VD-591):** bỏ regex một-nhóm thay bằng scanner ký tự
  theo đúng lexer thật (`script.rs`/`quoted.rs`/`token.rs`): chuỗi thường/đa
  dòng/thô/bytes/path gồm tiền tố, nội suy `{expr}` đệ quy (kể cả chuỗi lồng),
  ký tự `'a'`, số chặt (`0..10` là RANGE, `1e-9` một FLOAT, `5.bit_or` không
  nuốt tên phương thức, đơn vị/pct một token), đủ 40 từ khoá, `test` theo ngữ
  cảnh `test fn`, định danh Unicode nguyên khối; thêm lớp `tok-fn` (tên hàm),
  `tok-type` cho kiểu dựng sẵn ở vị trí kiểu, `tok-interp` cho dấu nội suy.
  Lỗi đã kiểm chứng trước khi sửa: khối `r"""…"""` của bài TOML/JSON vỡ màu
  thành nhiều đoạn chuỗi xen code, nội suy lồng chuỗi cắt sai biên, `'#'`
  bị nuốt thành comment, `Tổng` bị cắt thành `T` + phần còn lại trơn.
- **Bỏ chọn engine:** gỡ segmented control + `<select id="engine">` ở trang
  chính, `<select>` trong widget và chip engine; tầng UI luôn gửi
  `engine: "vm"`, bỏ `defaultEngine` khỏi `playground.json` (`worker.js`
  không đổi một dòng). Focus ô nhập liệu không đóng khung màu (bỏ viền đỏ).

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| E2 trên `web/dist` mới (harness CDP, VM — UI không còn chọn engine) | **12/12** |
| Node kiểm scanner | round-trip đủ 12 bài; ~30 ca biên đạt (`r"""` TOML một token chuỗi, nội suy lồng, `0..10`, `1e-9`, `'#'`, `Tổng`, `5.bit_or`) |
| agent-browser cục bộ desktop + mobile 390px | hero/widget hiện đủ, logo header tải thật, không còn phần tử chọn engine; `print` lớp `tok-fn`, nội suy có màu riêng |
| agent-browser trên site sống sau deploy | logo + favicon đúng, engineUI=0; bấm Chạy widget hero → `Xin chào, ViScript!`, exit 0 |
| `./vis-dev gate --fast` (`ps`) | PASS (smoke 78/78) |
| `./vis-dev gate --fast` (`psvn`) | PASS 4369/4369 |

## 3. Thay đổi

- 18 tệp trong hai commit `ce01657d` (ST-506) + `d2b782f0` (ST-507):
  `web/**` (trang chủ, highlight scanner, app/playground bỏ chọn engine, style,
  brand icon, guide logo), `bin/vis-web-build`; sổ `agent/DECISIONS.md`
  VD-590/591; `QUEUE` **957**; index **580**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** trên cả `ps` và `psvn` (4369/4369, smoke 78/78).
- Conformance giữ nguyên **577/577**; không cần `vis-diff`: 0 tệp Rust đổi.

## 5. Kiểm chứng subagent

Fleet song song trong đợt: audit tô cú pháp bằng ảnh chụp + đối chiếu SPEC-lex,
review tokenizer độc lập (Iceman + Muse) cùng kết luận chuyển scanner,
review diff nút play hai lượt, kiểm thử nút play bằng agent-browser hai bản,
khảo sát cấu trúc 4 site anh em + kiểm chứng số liệu trang chủ, đối chiếu
thiết kế SPA fallback nginx. Các điểm P1/P2 có bằng chứng đều đã sửa ở phiên
chính trước commit (padding/nút trong khung, scanner, try/finally widget).

## 6. Việc tiếp theo

- **Mini-game điều khiển nhân vật bằng code** (mobile-first): thiết kế +
  prototype chơi được ngoài repo đã xong (phương án A: ViScript in khung hình
  `frame:`/`end:`, host vẽ canvas phát lại; D-pad chèn bước vào `cac_buoc`,
  xem trước JS có nhãn). Đợt tích hợp riêng ngay sau đợt này.
- Bin-hardening đợt 3 (B `-e`) theo bản đồ v3.
