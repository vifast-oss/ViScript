<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chỉ thị Cập nhật Web, UI/UX, README & Tài liệu Đa ngữ (`VI` / `EN` / `JA`) — Hậu phát hành `v0.5.0` (`VD-863`)

> **Vai trò tệp**: Bản chỉ thị kiến trúc & thiết kế từ **Agent 0** cho **Agent 2** triển khai **Sóng W (`ST-829..ST-834`)** ngay sau khi `v0.5.0` đã phát hành chính thức (`2026-12-13`).
> **Mục tiêu cốt lõi** (chỉ đạo trực tiếp của chủ dự án):
> 1. **Đưa Tải xuống / Cài đặt và Chạy thử trực tiếp lên ĐẦU trang web (above-the-fold)** — người dùng vào `viscript.vifast.org` thấy ngay cả **2 hành động chính** trong màn hình đầu tiên mà không cần cuộn.
> 2. **Nâng cấp UI/UX toàn diện** — gọn, hiện đại, rõ phân cấp thị giác, bỏ câu chữ nội bộ dev, tinh gọn các mục trùng lặp, mượt trên cả desktop lẫn mobile.
> 3. **Mở rộng đa ngữ đầy đủ 3 ngôn ngữ `VI` · `EN` · `JA`** cho **Website** (`/` · `/en/` · `/ja/`), **README gốc** (`README.md` · `README.en.md` · `README.ja.md`), **Tài liệu hướng dẫn** (`docs/en/` · `docs/ja/`) và **chẩn đoán WASM trong sân chơi** (`VIS_LANG=vi|en|ja`).

---

## 1. Bất biến & Hàng rào kỹ thuật (KHÔNG được phá)

1. **CSP chặt tuyệt đối** ([`web/index.html`](../web/server/static/index.html), [`web/server/main.vis`](../web/server/main.vis)):
   - `script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none';`
   - **CẤM** inline `<script>`, **CẤM** inline `style="..."` hoặc `onclick="..."`, **CẤM** CDN font/CSS/JS ngoài. Mọi logic nằm trong tệp `.js` ngoài, mọi style trong `.css` ngoài.
2. **Bản sắc giao diện hệ sinh thái ViFast (`VD-589`/`VD-590`)**:
   - Giữ bảng màu nền ấm + điểm nhấn đỏ đặc trưng: giấy kem `--paper: #fff8ec`, bề mặt `--surface: #fffcf7`, mực nâu đậm `--ink: #3b2a22`, đỏ điểm nhấn `--accent: #c0392b`, ô code tối `--editor-bg: #2a1d16`.
   - **Typography tách theo ngôn ngữ (`:lang`)**:
     - `html[lang="vi"]` và `html[lang="en"]`: giữ font hệ thống hiện tại trong [`web/style.css`](../web/server/static/style.css) (KHÔNG đưa `system-ui` CJK lên đầu để không tách dấu tiếng Việt).
     - `html[lang="ja"]`: thêm block `:lang(ja)` dùng stack Nhật sắc nét (`"Hiragino Sans", "Hiragino Kaku Gothic ProN", "Yu Gothic", "Noto Sans JP", Meiryo, sans-serif`) để Kanji/Kana không bị chữ mỏng xấu trên macOS/Windows/Linux.
3. **Ngân sách & Cổng kho bắt buộc**:
   - `bin/vis-web-build --apply`: wasm gzip-9 **≤ 2 MiB** (`2097152 B`), `node --check` mọi `.js`, sidecar `.license` (R3) cho mọi `.json`/`.txt`, `SHA256SUMS` nguyên tử + tự verify.
   - **`doc-examples` (`BLOCK_COUNT = 31`)**: `test/doc-examples/doc_examples.py` quét `docs/*.md` cấp 1 — **bắt buộc đặt tài liệu EN/JA vào thư mục con `docs/en/` và `docs/ja/`** (không tạo thêm tệp `.md` mới chứa khối ```` ```vis ```` ở cấp 1 `docs/` để không làm vỡ ngưỡng 31!).
   - **`readme-examples` (11/11)**: khi cải tiến [`README.md`](../README.md) tiếng Việt, giữ xanh đủ các khối mẫu được cổng kiểm tra.
   - **`vis-docs-check`**: tự động kiểm liên kết tương đối trong `*.md` gốc (`README.md`, `README.en.md`, `README.ja.md`) và toàn bộ `docs/**/*.md` — mọi tệp `.md` mới bắt buộc có header `<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->` (R3) và 0 liên kết gãy.
   - **Bất biến lõi**: 0 `unsafe`, 1 dep `regex-lite`, `VBC1 = 2`, `Value = 32 B`, `API-STD = 419/27`, `API-CODES = 57`, `R8 ≤ 40`.

---

## 2. Thiết kế UI/UX Trang chủ & Sân chơi (Ưu tiên Tải xuống + Chạy thử lên đầu trang)

### 2.1 Kiến trúc màn hình đầu tiên (Above-the-Fold — Desktop 1440×900 & Mobile 390×844)

Hiện tại trong [`web/index.html`](../web/server/static/index.html), mục **Cài đặt / Tải xuống** đang bị chôn tận dòng 186 (mục thứ 6, gần chân trang) và ô chạy thử đầu trang chỉ có 2 dòng `print("Xin chào, {tên}!")`. Cần tổ chức lại **Hero 2 cột cân đối** (xếp dọc gọn trên mobile):

```text
+------------------------------------------------------------------------------+
| [ViFastScript]  Chạy code · Tour · Bắt đầu · Lỗi · Trò chơi · Tra cứu  [VI|EN|JA] [GitHub] |
+------------------------------------------------------------------------------+
|  CỘT TRÁI (52%): Giá trị cốt lõi + TẢI XUỐNG / CÀI ĐẶT NGAY                  |  CỘT PHẢI (48%): CHẠY THỬ NGAY (LIVE WASM)  |
|  ★ v0.5.0 Mới nhất · Mã nguồn mở · Không unsafe                             |  [Xin chào] [Đơn vị] [Pipe & Option] [Async] |
|  <h1>Ngôn ngữ gọn như Python, chặt như Rust — chạy ngay trong 1 lệnh.</h1>  |  +----------------------------------------+ |
|  <p>Kiểu tĩnh, đơn vị đo trong kiểu, đa ngữ vi/en/ja, biên dịch WASM...</p> |  | 1 | let dl = [12, 5, 20, 8]            | |
|                                                                              |  | 2 | let kq = dl |> ...                 | |
|  +--- HỘP TẢI XUỐNG & CÀI ĐẶT NHANH (đặt NGAY TRÊN ĐẦU TRANG) -----------+  |  | ...                         [Copy][▶]  | |
|  | [Linux / macOS]  [Windows]  [Tải file trực tiếp]  [VS Code]           |  |  +----------------------------------------+ |
|  | $ curl -fsSL https://github.com/.../install.sh | sh          [Sao chép]|  |  > Kết quả (WASM · local · 0ms cài đặt)   | |
|  | [⬇ Tải v0.5.0 (GitHub Releases)]  [Sân chơi đầy đủ ↗]  [Tour 20 bài]  |  |  ...                                      | |
|  +-----------------------------------------------------------------------+  |  +----------------------------------------+ |
|  4 chỉ số gọn sạch: 419 hàm std · 27 module · 0 unsafe · v0.5.0             |  Sửa mã rồi bấm ▶ hoặc Ctrl+Enter · Mở lớn ↗|
+------------------------------------------------------------------------------+
```

**Yêu cầu cụ thể cho từng thành phần Hero**:

1. **Hộp Tải xuống & Cài đặt nhanh (`Quick Install / Download Card`) ngay trong Hero**:
   - Tự phát hiện hệ điều hành mặc định (`navigator.userAgentData?.platform` / `navigator.platform` / `navigator.userAgent`): Windows tự chọn tab **Windows**, Linux/macOS tự chọn tab **Linux / macOS**; không có JS vẫn hiển thị sạch cả lệnh cài chính (progressive enhancement).
   - **4 tab gọn** (kích thước nút tối thiểu 44px cho cảm ứng, hỗ trợ phím mũi tên chuẩn WAI-ARIA `role="tablist"` / `role="tab"` / `role="tabpanel"`):
     - **Tab 1 — Linux / macOS**: 1 dòng `curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh` + nút **Sao chép 1 chạm** có phản hồi `✓ Đã chép` (`aria-live="polite"`). Ghi chú ngắn 1 dòng cho macOS Gatekeeper (`xattr -d com.apple.quarantine`).
     - **Tab 2 — Windows (PowerShell)**: 2 dòng lệnh cài chuẩn `install.ps1` + nút **Sao chép 1 chạm**.
     - **Tab 3 — Tải trực tiếp (`v0.5.0`)**: nút dẫn thẳng tới [GitHub Release `v0.5.0`](https://github.com/vifast-oss/ViScript/releases/tag/v0.5.0) kèm liên kết tải nhanh các gói chính (Linux x64, macOS Apple Silicon, macOS Intel nếu có trong release, Windows x64, `SHA256SUMS`) — kiểm tra chính xác tên 13 asset thật từ Release `v0.5.0` để **0 link 404**!
     - **Tab 4 — VS Code (`.vsix`)**: nút tải `viscript-0.5.0.vsix` + lệnh `code --install-extension viscript-0.5.0.vsix` có nút sao chép.
   - **CTA chính rõ phân cấp**:
     - Nút chính nổi bật (`btn--primary`): **⬇ Tải ViScript `v0.5.0`** (cuộn mượt xuống bảng tải chi tiết hoặc mở tab Tải trực tiếp / Releases) + nút hành động phụ nổi bật **▶ Mở Sân chơi đầy đủ** (`./playground.html`) + **Học theo Tour 20 bài**.

2. **Khung Chạy thử trực tiếp (`Hero Interactive Playground`) với 4 Preset nổi bật của `v0.5.0`**:
   - Nằm ngay cột phải trên desktop (và ngay dưới hộp cài đặt trên mobile — không cần cuộn sâu).
   - Có **4 tab mẫu bấm chuyển tức thì** (kèm nút **▶ Chạy**, **↻ Khôi phục**, **Sao chép**, và liên kết **Mở lớn trong Sân chơi ↗** truyền mã/preset qua URL hash/query):
     1. **Xin chào / Cơ bản**: biến Unicode, nội suy định dạng `{x:,.2}`, kiểm kiểu tĩnh.
     2. **Đơn vị & Kiểu an toàn**: `1kb + 1kib`, `2h + 30m`, `Option` không `null` ngầm (`??`).
     3. **Pipe `|>` & `Option`/`Result` (`v0.5.0`)**: chuỗi `.filter()`/`.map()`, cắt lát `xs[..3]`, `in`/`not in`, `with` lồng chấm.
     4. **Bản ghi, `trait` & `spawn`/`chan`**: `type`/`impl` gọn như Rust + đồng thời `spawn`/`chan` gọn như Go.
   - **Mọi preset ở cả VI, EN, JA phải được chạy kiểm chứng thật bằng `vis run` / WASM (exit 0, đầu ra đẹp, ≤ 12 dòng gọn vừa khung)**!
   - Khi mở trang, có thể **hiển thị sẵn đầu ra mẫu tĩnh (hoặc chạy tự động 1 lần sau khi worker sẵn sàng mà không giật layout)** để người mới thấy ngay kết quả trước cả khi bấm nút.

3. **Dọn nội dung & nâng cấp UI/UX phần thân trang chủ**:
   - **Bỏ hoàn toàn ngôn từ nội bộ dev** khỏi giao diện công khai: thay `"trên main (v0.5.0 phát hành 2026-12-13)"` và `"(main, v0.5.0 released 2026-12-13; v0.4.0 đóng băng 318)"` bằng câu sản phẩm tự nhiên (vd: `"419 hàm chuẩn · 27 module"`, `"0 unsafe trong mã lõi"`, `"v0.5.0 · 3 hệ điều hành"`, `"20 bài tour chạy trực tiếp"`).
   - **Gộp 3 khối lặp (`why-vi` + `origin-vi` + `features-vi`) thành 2 khối sắc nét, không lặp ý**:
     - Khối 1 — **4 điểm mạnh cốt lõi** (lưới 2×2 hoặc 4 cột desktop): (1) Cú pháp gọn như Python, (2) Kiểu tĩnh & `type`/`impl` như Rust (0 `unsafe`, không `null`), (3) Số có đơn vị đo + thư viện chuẩn 419 hàm / 27 module, (4) Đồng thời `spawn`/`chan` + chạy WASM cục bộ.
     - Khối 2 — **Điểm mới nổi bật ở `v0.5.0`** (dải thẻ gọn: ràng buộc generic `[T: Trait]`, 20 method `Option`/`Result`, pipe `|>` đa đối số + `_`, `in`/`not in`, cắt lát `xs[a..b]`, format spec mở rộng, REPL v2, chẩn đoán đa ngữ `vi`/`en`/`ja`).
   - **Khối Hướng dẫn bắt đầu nhanh (3 bước 60 giây)** + **Tour 20 bài & Sân chơi** + **Hệ sinh thái ViFast** + **Footer**.
   - **Nâng cấp trang Sân chơi (`playground.html`)**:
     - Thanh công cụ gọn hơn: thêm nút **Đặt lại mã gốc**, hiển thị rõ shortcut `Ctrl+Enter` / `⌘+Enter`, giữ nút **Tải `.vis`** & **Sao chép**, hộp `stdin` thu gọn bằng `<details>` (mở sẵn khi bài học có dùng `io.read_line`, tránh chiếm diện tích thừa với bài thường!).
     - Nút chọn ngôn ngữ chẩn đoán tự đồng bộ theo ngôn ngữ trang (`vi` / `en` / `ja`) và có thể đổi nhanh ngay trên thanh sân chơi!

---

## 3. Kiến trúc Web Đa ngữ (`VI` · `EN` · `JA`)

### 3.1 Cấu trúc URL tĩnh sạch & chuẩn SEO

Giữ tiếng Việt làm gốc (`/`) để **không vỡ bất kỳ liên kết cũ nào**, đồng thời bổ sung cây thư mục song song `/en/` và `/ja/`:

| Ngôn ngữ | Trang chủ | Sân chơi | Hướng dẫn / Tour |
|---|---|---|---|
| **Tiếng Việt** (`vi`, mặc định) | `/` (`web/index.html`) | `/playground.html` | `/guide/tour.html`, `/guide/bat-dau-nhanh.html`, `/guide/loi-thuong-gap.html`, `/guide/mini-game.html`, `/guide/tra-cuu.html` |
| **English** (`en`) | `/en/` (`web/en/index.html`) | `/en/playground.html` | `/en/guide/tour.html`, `/en/guide/getting-started.html`, `/en/guide/common-errors.html`, `/en/guide/reference.html` |
| **日本語** (`ja`) | `/ja/` (`web/ja/index.html`) | `/ja/playground.html` | `/ja/guide/tour.html`, `/ja/guide/getting-started.html`, `/ja/guide/common-errors.html`, `/ja/guide/reference.html` |

*(Ghi chú ưu tiên: `mini-game` có thể đặt link về bản chung hoặc bản dịch ở lát sau nếu muốn giữ gọn Sóng W đầu tiên — nhưng `/en/` + `/en/playground.html` + 4 trang `/en/guide/*` và `/ja/` + `/ja/playground.html` + 4 trang `/ja/guide/*` đều phải đầy đủ, **0 trang 404**, **0 câu tiếng Việt sót lại trên trang EN/JA** trừ tên riêng `ViScript`/`ViFast` và mã lỗi `VSxxxx`.)*

### 3.2 Tái dùng tài nguyên chung — KHÔNG nhân bản JS/CSS/WASM

- Toàn bộ `/en/*` và `/ja/*` dùng **chung 1 bộ** `style.css`, `app.js`, `playground.js`, `worker.js`, `repl.js`, `highlight.js`, `nav.js`, `brand/*`, và `assets/vis-wasm-run-<sha8>.wasm` qua đường dẫn tương đối (`../style.css`, `../../style.css`, hoặc đường tuyệt đối gốc `/style.css`, `/playground.json` — **khuyên dùng đường dẫn gốc tuyệt đối `/...` cho asset tĩnh dùng chung** và kiểm bằng `new URL("/playground.json", location.origin)` hoặc tham số `data-root` để hoạt động cả khi test local!).
- Tạo **`web/i18n.js`** nhẹ (< 150 dòng) chứa từ điển chuỗi UI cho phần JS dùng chung (`vi`, `en`, `ja`):
  - Nhãn nút: `Run` / `Chạy` / `実行`, `Copy` / `Sao chép` / `コピー`, `Copied` / `Đã chép` / `コピー済み`, `Reset` / `Khôi phục` / `リセット`, `Download .vis`, trạng thái worker (`ready` / `running` / `timeout` / `error`), `aria-label` của `nav.js` (`Mở menu` / `Open menu` / `メニューを開く`), câu chú thích REPL và hộp cài đặt.
  - Tự đọc `document.documentElement.lang` (`"vi"` | `"en"` | `"ja"`).
- **Bài học Sân chơi đa ngữ**:
  - Giữ `web/server/static/examples.json` nguyên schema và kiểm cứng bởi `bin/vis-web-build` (nguồn sự thật `vi-du/*.vis`).
  - Thêm bảng dịch tiêu đề & mô tả nhẹ `web/examples-i18n.json` (`+ .license`) ánh xạ `id -> { en: { title, description }, ja: { title, description } }` để không phải nhân bản 20 tệp code (hoặc giữ nguyên code mẫu từ `vi-du/*.vis`, còn 4 preset trên Hero dùng bản comment/output tương ứng từng ngôn ngữ VI/EN/JA!).

### 3.3 Bộ chuyển ngôn ngữ (`Language Switcher`) & SEO

- Đặt bộ chọn ngôn ngữ gọn trong `.mainnav` ngay cạnh nút GitHub: `VI | EN | JA` (dạng pill/dropdown nhỏ gọn, đánh dấu `aria-current="true"` cho ngôn ngữ hiện tại, hoạt động cả trên desktop lẫn thanh mobile của `nav.js` mà không làm vỡ hàng icon!).
- **Giữ đúng trang tương ứng khi chuyển ngôn ngữ** (ví dụ đang ở `/guide/tour.html` bấm `EN` → `/en/guide/tour.html`, bấm `JA` → `/ja/guide/tour.html`; khai báo bảng ánh xạ trong `nav.js` hoặc thẻ `<link rel="alternate" hreflang="en" href="...">` ngay trên từng trang HTML — dùng trực tiếp `<link rel="alternate" hreflang="...">` làm **một nguồn sự thật duy nhất** cho cả SEO lẫn nút chuyển ngôn ngữ!).
- **KHÔNG ép chuyển hướng tự động** bằng JS khi người dùng mở thẳng URL `/`, `/en/`, `/ja/` (tránh phá SEO crawler và làm người dùng không thể tự chọn lại tiếng Việt). Có thể lưu lựa chọn vào `localStorage` chỉ để hiển thị gợi ý nhẹ nếu muốn, hoặc để chuyển chủ động là sạch nhất.
- **Đủ thẻ SEO trên mọi trang HTML**:
  - `<html lang="vi|en|ja">`
  - `<link rel="canonical" href="https://viscript.vifast.org/...">`
  - `<link rel="alternate" hreflang="vi" href="...">`, `hreflang="en"`, `hreflang="ja"`, `hreflang="x-default"` (trỏ về `/en/` hoặc `/` — chốt `x-default` trỏ `/en/` cho tìm kiếm quốc tế, `vi` trỏ `/`, `ja` trỏ `/ja/`).
  - `og:locale` (`vi_VN` / `en_US` / `ja_JP`) + `og:locale:alternate`, `<title>` và `<meta name="description">` viết tự nhiên theo từng ngôn ngữ.
  - Cập nhật [`web/sitemap.xml`](../web/server/static/sitemap.xml) liệt kê đủ mọi URL `/`, `/en/*`, `/ja/*`.

### 3.4 Chẩn đoán WASM đa ngữ ngay trong trình duyệt (`ST-829` — mở rộng nhỏ ở `vis-host-wasm`)

- Hiện [`vis-host-wasm/src/bin/vis-wasm-run.rs`](../vis-host-wasm/src/bin/vis-wasm-run.rs) và `vis-host-wasm/src/runner.rs` chưa đọc `VIS_LANG` từ môi trường WASI, trong khi `vis-diag` đã có sẵn `MsgId` 3 ngôn ngữ `vi`/`en`/`ja` (`ST-825`/`VD-858`)!
- **Bổ sung gọn trong `vis-host-wasm` + `web/worker.js`**:
  - `vis-wasm-run` đọc env `VIS_LANG` (hoặc cờ `--lang vi|en|ja`, mặc định `vi` để giữ 100% tương thích ngược & parity 390/390 trên WASI sem!).
  - `web/worker.js` truyền thêm `VIS_LANG=${lang}` vào mảng env WASI khi chạy từ trang `/en/` (`en`) hoặc `/ja/` (`ja`) — người dùng quốc tế chạy thử code sai kiểu trên web sẽ thấy ngay lỗi bằng **tiếng Anh** hoặc **tiếng Nhật**!
  - Kiểm tra ngân sách: xác nhận `vis-wasm-run.wasm` sau gzip-9 vẫn **≤ 2 MiB** và `./bin/vis-targets --wasm` vẫn **390/390, rc=0**.

### 3.5 Cập nhật `bin/vis-web-build` & `web/deploy/nginx.conf`

- [`bin/vis-web-build`](../bin/vis-web-build):
  - Copy thêm `web/en/`, `web/ja/`, `web/i18n.js`, `web/install-tabs.js` (nếu tách riêng), `web/examples-i18n.json` vào `$DIST/`.
  - Mở rộng bước `node --check` phủ mọi tệp `.js` mới trong `$DIST/`.
  - Kiểm tự động không có liên kết nội bộ bị gãy trong `web/dist` (kiểm nhanh bằng python3 trong `vis-web-build` hoặc script test riêng: mọi `href`/`src` cục bộ trong `*.html` đều trỏ tới file tồn tại trong `$DIST/`!).
  - Đảm bảo mọi `.json`/`.txt` trong `web/` có sidecar `.license` (R3) và `SHA256SUMS` tự verify PASS.
- [`web/server/main.vis`](../web/server/main.vis):
  - Đảm bảo `/en/` và `/ja/` (và `/en/guide/`, `/ja/guide/`) phục vụ `index.html` với đầy đủ header bảo mật (CSP, `X-Content-Type-Options`, `X-Frame-Options`, `Cache-Control: no-cache`) giống `/` và `\.html$`.

---

## 4. Kế hoạch Bổ sung README & Tài liệu Tiếng Anh (`EN`) + Tiếng Nhật (`JA`)

### 4.1 Bộ 3 README gốc đồng bộ

Thêm dải chuyển ngôn ngữ ngay đầu cả 3 tệp (dưới logo):
`[Tiếng Việt](README.md) · [English](README.en.md) · [日本語](README.ja.md)`

| Tệp | Yêu cầu nội dung & Chất lượng |
|---|---|
| [`README.md`](../README.md) *(VI — tinh chỉnh)* | Thêm thanh chuyển ngôn ngữ `VI · EN · JA` ngay đầu; làm nổi bật 2 đường vào chính (**Chạy thử ngay trên trình duyệt** + **Cài đặt 1 dòng `v0.5.0`**); bổ sung 1 đoạn ngắn giới thiệu điểm mới nổi bật của `v0.5.0` (generic bounds, `Option`/`Result` methods, pipe `|>`, `in`, cắt lát, REPL v2, `--lang vi|en|ja`). **Giữ xanh 100% 11/11 khối `readme-examples`**. |
| `README.en.md` *(EN — mới)* | Viết tiếng Anh tự nhiên theo phong cách tài liệu Rust/Go/Zig (không dịch word-by-word): tagline sắc gọn, **Quick Install** (Linux/macOS/Windows/VS Code), **Try Online** (`/en/`), **60-Second Tour** khoe cú pháp thật `v0.5.0` (kiểu tĩnh, đơn vị đo `1kb + 1kib`, `Option`/`Result`, pipe `|>`, `trait`/`impl`, `spawn`/`chan`), bảng tổng quan 419 hàm / 27 module, `--lang en`, kiến trúc 0 `unsafe` & capability sandbox, liên kết tới `docs/en/` và `CHANGELOG.md`. |
| `README.ja.md` *(JA — mới)* | Viết tiếng Nhật kỹ thuật tự nhiên (văn phong tài liệu Rust/Go tiếng Nhật chuẩn, thuật ngữ nhất quán như `静的型付け`, `単位付き数値`, `ケーパビリティ`, `サンドボックス`): インストール (`curl` / PowerShell / VS Code), ブラウザで今すぐ試す (`/ja/`), 60秒クイックスタート (`v0.5.0` コード例), 主な特徴 (`0 unsafe`, 419標準関数/27モジュール, `--lang ja`), `docs/ja/` への案内. |

### 4.2 Bộ tài liệu lõi trong `docs/en/` và `docs/ja/`

*Lưu ý quan trọng*: đặt toàn bộ bản EN trong `docs/en/` và bản JA trong `docs/ja/` (KHÔNG thêm tệp mới vào cấp 1 `docs/` để không đụng `BLOCK_COUNT = 31` của `doc-examples`, đồng thời vẫn được `bin/vis-docs-check` kiểm 100% liên kết tương đối!). Thêm thanh `Tiếng Việt | English | 日本語` vào đầu [`docs/README.md`](../docs/README.md).

**Lô 1 — 5 tài liệu cốt lõi mỗi ngôn ngữ (bắt buộc trong Sóng W)**:
1. `docs/en/README.md` & `docs/ja/README.md`: Mục lục tài liệu, lộ trình học nhanh, bản đồ sang tài liệu chi tiết.
2. `docs/en/getting-started.md` & `docs/ja/getting-started.md`: Cài đặt qua `visup` (Linux/macOS/Windows), chạy tệp `.vis`, REPL v2, `vis new`/`check`/`test`/`fmt`, VS Code `.vsix`, bảng mã thoát (`0/1/2/3/101`), giới hạn đã biết `v0.5.0` (CSPRNG Windows `VS0604`, `visup update` theo kênh).
3. `docs/en/tour.md` & `docs/ja/tour.md`: Chuyến tham quan cú pháp `v0.5.0` đầy đủ (biến `let`/`var`, kiểu tĩnh & `Option`/`Result`, 20 method lõi, đơn vị đo, `type`/`enum`/`match` vét cạn, `trait`/`impl` & ràng buộc generic `[T: Trait]`, `|>` đa đối số + `_`, `in`/`not in`, cắt lát `xs[a..b]`, `with` lồng chấm, format spec, `spawn`/`chan`/`async`).
4. `docs/en/cli.md` & `docs/ja/cli.md`: Toàn bộ lệnh `vis` (`run`, `check`, `test`, `fmt`, `repl`, `doc`, `explain`, `pkg`, `bundle`, `lsp`, `watch`), cờ `--lang en|ja` / `VIS_LANG` / `[diagnostics] lang` trong `vis.toml`, và mô hình quyền `--strict-caps` / `--grant`.
5. `docs/en/stdlib-overview.md` & `docs/ja/stdlib-overview.md`: Bản đồ đầy đủ **27 module / 419 hàm** (`std.*`) + phương thức nội tại của `Option`/`Result`/`list`/`str`/`map`/`set`/`stream`/`bytes` kèm ví dụ ngắn thực tế.

**Lô 2 — Tài liệu chuyển đổi & gỡ lỗi (nên làm nối tiếp ngay nếu còn nhịp)**:
- `docs/{en,ja}/from-python.md` (Chuyển từ Python sang ViScript)
- `docs/{en,ja}/from-rust.md` (Chuyển từ Rust sang ViScript)
- `docs/{en,ja}/diagnostics-and-errors.md` (Hệ mã lỗi `VSxxxx`, `vis explain --lang en|ja`, cách xử lý lỗi `Option`/`Result`/`?`/`.context()`)

---

## 5. Lộ trình thực thi từng lát cho Agent 2 — Sóng W (`ST-829..ST-834`)

> **Thứ tự ưu tiên**: Thực thi trọn **Sóng W (`ST-829..ST-834`)** ngay sau phát hành `v0.5.0` để đẩy trải nghiệm người dùng công khai và độ phủ quốc tế (VI/EN/JA), sau đó mới sang **`v0.5.1` bảo trì lõi (`ST-835..ST-837`)** trong [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md).

| Task | Phạm vi & Đầu ra chính | Cổng nghiệm thu bắt buộc |
|---|---|---|
| **ST-829** | **Hạ tầng WASM đa ngữ + Thiết kế lại Trang chủ `VI` ưu tiên Tải xuống & Chạy thử trên đầu trang**:<br>• `vis-host-wasm`: hỗ trợ `VIS_LANG=vi|en|ja` (mặc định `vi`) + test unit.<br>• `web/worker.js` + `web/i18n.js`: truyền `VIS_LANG` theo `html[lang]`, từ điển chuỗi UI chung (`vi`/`en`/`ja`), nút chuyển ngôn ngữ trong `nav.js` đọc `<link rel="alternate" hreflang>`.<br>• `web/index.html` + `web/style.css` + `web/install-tabs.js` (hoặc tích hợp gọn): Hero 2 cột đưa **Hộp Tải xuống/Cài đặt 4 tab OS** + **Khung Chạy thử WASM 4 preset `v0.5.0`** lên ngay đầu trang; gộp gọn phần thân, bỏ chữ nội bộ dev, thêm `:lang(ja)` typography.<br>• Cải tiến `web/playground.html` (thu gọn `stdin`, nút Reset, đồng bộ `--lang`). | `bin/vis-web-build --apply` PASS (gzip ≤ 2 MiB, `node --check`, `SHA256SUMS`); `./bin/vis-targets --wasm` **390/390, rc=0**; kiểm tra trực tiếp trên trình duyệt desktop (1440×900) + mobile (390×844): **cả Tải xuống lẫn Chạy thử nằm ngay màn hình đầu**, 0 lỗi CSP/console, 0 tràn ngang. |
| **ST-830** | **Website Tiếng Anh (`/en/`) hoàn chỉnh**:<br>• `web/en/index.html` (cùng bố cục Hero ưu tiên Tải xuống + Chạy thử 4 preset tiếng Anh), `web/en/playground.html`, `web/en/guide/{tour,getting-started,common-errors,reference}.html`.<br>• `web/examples-i18n.json` (+ `.license`) phần `en`.<br>• Cập nhật `bin/vis-web-build` (copy `en/`, kiểm link cục bộ trong `dist/`, `node --check`) và `web/deploy/nginx.conf` (đủ header bảo mật cho `/en/`). | `bin/vis-web-build --apply` PASS; mở `/en/` và `/en/playground.html` chạy thử code lỗi thấy chẩn đoán **tiếng Anh** thật từ WASM; chuyển đổi `VI ↔ EN` giữ đúng trang tương ứng; 0 câu tiếng Việt sót. |
| **ST-831** | **Website Tiếng Nhật (`/ja/`) hoàn chỉnh + SEO & Deploy `jp`**:<br>• `web/ja/index.html` (Hero ưu tiên Tải xuống + Chạy thử 4 preset tiếng Nhật), `web/ja/playground.html`, `web/ja/guide/{tour,getting-started,common-errors,reference}.html`.<br>• Hoàn thiện phần `ja` trong `web/examples-i18n.json` và `web/i18n.js`.<br>• Đồng bộ `<link rel="alternate" hreflang="vi|en|ja|x-default">` trên mọi trang VI/EN/JA + cập nhật `web/sitemap.xml`.<br>• Kiểm thử 3 ngôn ngữ trên `web/dist`, deploy lên `jp` qua `web/deploy/vis-web-deploy.sh --apply` và kiểm sống HTTPS. | `bin/vis-web-build --apply` PASS; mở `/ja/` và `/ja/playground.html` chạy thử thấy chẩn đoán **tiếng Nhật** thật từ WASM, font Nhật sắc nét không hỏng dấu tiếng Việt bên `/`; `curl -sI` kiểm 200 + CSP + `no-cache` trên `/`, `/en/`, `/ja/`, `/healthz`. |
| **ST-832** | **README đa ngữ (`README.md` tinh chỉnh + `README.en.md` + `README.ja.md`)**:<br>• Thêm thanh chuyển `Tiếng Việt · English · 日本語` ở đầu cả 3 tệp.<br>• Nâng cấp đầu `README.md` nổi bật Tải xuống `v0.5.0` & Chạy thử web (giữ nguyên 11/11 khối `readme-examples`).<br>• Soạn trọn vẹn `README.en.md` và `README.ja.md` tự nhiên, đúng số liệu `v0.5.0` (419 hàm / 27 module, 13 asset, `--lang en|ja`, liên kết khớp `docs/en/` & `docs/ja/`). | Mọi khối mã ví dụ ViScript trong `README.en.md` & `README.ja.md` đều chạy thử qua `vis check`/`vis run` xanh; `./vis-dev check </dev/null` PASS (gồm `readme-examples` 11/11 + `vis-docs-check` 0 link gãy). |
| **ST-833** | **Tài liệu lõi Tiếng Anh (`docs/en/`) — 5 tài liệu chuẩn**:<br>• `docs/en/{README,getting-started,tour,cli,stdlib-overview}.md` (kèm SPDX R3 + thanh chuyển ngôn ngữ, liên kết chéo sạch từ `docs/README.md`).<br>• Mọi ví dụ `.vis` trong 5 tệp phải được kiểm chạy thật (không bịa API/cú pháp). | `./bin/vis-docs-check` OK; `./vis-dev check </dev/null` PASS (`doc-examples` giữ nguyên `BLOCK_COUNT = 31` không vỡ); chạy smoke toàn bộ khối code ViScript trong `docs/en/` bằng `vis check` 0 lỗi. |
| **ST-834** | **Tài liệu lõi Tiếng Nhật (`docs/ja/`) — 5 tài liệu chuẩn + Đối chiếu tổng thể**:<br>• `docs/ja/{README,getting-started,tour,cli,stdlib-overview}.md` (kèm SPDX R3 + thanh chuyển ngôn ngữ).<br>• Tùy chọn thêm `docs/{en,ja}/from-python.md` & `diagnostics-and-errors.md` nếu sạch nhịp.<br>• Chốt báo cáo `R162`, đồng bộ `QUEUE`/`ACTIVE`/`STATE`/`ROADMAP`, đẩy `origin/main`. | `./bin/vis-docs-check` OK; `./bin/vis-state-check` OK; `python3 test/report/check_report.py --all` PASS; `./vis-dev check </dev/null` PASS; kiểm smoke toàn bộ khối code trong `docs/ja/` xanh 100%. |

---

## 6. Tiêu chí nghiệm thu cuối của Sóng W (Checklist trước khi đóng `R162`)

- [ ] **Above-the-fold**: Trên màn hình 1440×900, vào `/`, `/en/`, `/ja/` thấy **ngay lập tức** cả nút/lệnh Tải xuống `v0.5.0` lẫn khung chạy thử WASM có kết quả mà không cần cuộn; trên mobile 390×844 không tràn ngang, nút ≥ 44px.
- [ ] **Đa ngữ thật từ giao diện tới chẩn đoán**: `/en/` trả lỗi WASM bằng tiếng Anh, `/ja/` trả lỗi WASM bằng tiếng Nhật, `/` giữ nguyên tiếng Việt; bộ chuyển `VI · EN · JA` hoạt động trên mọi trang không 404.
- [ ] **Tải xuống không có link hỏng**: 100% link tải binary/installer/`.vsix`/`SHA256SUMS` trên web & 3 README khớp tên asset thật trên GitHub Release `v0.5.0`.
- [ ] **An ninh & cổng sạch**: CSP nghiêm ngặt không inline script/style; `bin/vis-web-build --apply` PASS (wasm gzip ≤ 2 MiB); `vis-docs-check` + `vis-state-check` + `check_report.py --all` + `./vis-dev check </dev/null` đều **PASS**; web đã deploy & kiểm sống trên `viscript.vifast.org`.
- [ ] **Kỷ luật commit**: tách rõ `[ST-829]`..`[ST-834]` khỏi `[ST-00]` sổ/báo cáo; **KHÔNG** lặp lại vòng xoáy hàng trăm micro-commit trên một file tài liệu (mỗi lát gom gọn, kiểm kỹ rồi commit sạch).
