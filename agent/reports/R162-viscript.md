<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R162 — Sóng W: web + README + tài liệu đa ngữ VI/EN/JA (`ST-829..834`, `VD-863`)

- **Round:** R162 (nối R161; `v0.5.0` đã tag + Release Latest 2026-12-13)
- **HEAD nền:** `fef93b85 [ST-834]`; sổ này là commit `[ST-00]` kế tiếp
- **Ngày:** 2026-12-14
- **Trạng thái:** Sóng W DONE (`ST-829..834`); web `/`, `/en/`, `/ja/` + README 3 ngữ + `docs/en/`, `docs/ja/` đã vào `main`, chờ deploy `jp` theo runbook

## 1. Các lát đã xong

| Task | Commit | Nội dung | Kiểm chứng |
|---|---|---|---|
| ST-829 | `636e093b` | `VIS_LANG`/`--lang` trên `vis-host-wasm`; hero Tải xuống (4 tab OS) + Chạy thử 4 preset; `web/i18n.js`, `install-tabs.js`; switcher `VI\|EN\|JA` từ hreflang | `vis-web-build --apply` PASS; `vis-targets --wasm` 390/390; test đa ngữ xanh |
| ST-830 | `84554531` | Bản EN `/en/` (index, playground, 4 guide); `examples-i18n.json`; chuỗi JS chung qua `t()`/`tf()`; kiểm link nội bộ dist; nginx `location = /en/index.html` | build PASS; link-check dist đạt |
| ST-831 | `2fe86f71` | Bản JA `/ja/` tương ứng; hreflang vi/en/ja/x-default→`/en/`; sitemap 19 URL | build PASS, wasm gzip-9 1659351 B ≤ 2097152 B |
| ST-832 | `51bcf43b` | Thanh `VI · EN · JA` đầu 3 README; `README.en.md` + `README.ja.md`; vá import `install-tabs.js`, thứ tự khởi tạo `nav.js` | khối mã EN/JA 11/11 qua `vis check`; `readme-examples` 11/11 |
| ST-833 | `cf6887c2` | `docs/en/` 5 tệp lõi (SPDX + thanh chuyển ngữ) | smoke 12/12 khối `vis check` PASS; `vis-docs-check` OK |
| ST-834 | `fef93b85` | `docs/ja/` 5 tệp; liên kết hai chiều vi/en/ja | smoke lũy kế 24/24 PASS; `vis-docs-check` OK 830 liên kết / 140 tệp |

## 2. Bất biến giữ nguyên

`VBC1 = 2`, `Value` 32 B, `API-STD = 419/27`, `API-CODES = 57`, 0 `unsafe`,
1 dep ngoài `regex-lite`, R8 ≤ 40, `doc-examples BLOCK_COUNT = 31` (tài liệu
EN/JA nằm ở thư mục con `docs/en/`, `docs/ja/`). CSP web giữ nguyên:
`script-src 'self' 'wasm-unsafe-eval'`, không inline script/style/handlers.

## 3. Đối chiếu độc lập (fleet đọc-only)

Hai vòng đối chiếu Muse + SubQ (`VD-511`) trên bản EN/JA: phát hiện và đã vá
đường dẫn `style.css` tương đối, 4 nút VI trong guide, sót văn xuôi ở
reference/tour/getting-started/playground, rò chuỗi JS cứng («Sao chép mã»,
«sẵn sàng»…) qua `i18n.js` + `tf()`, lỗi TDZ `pageLang` trong `nav.js` và
thiếu import `i18n.js` trong `install-tabs.js`.

## 4. Nợ còn


- Deploy `jp` bằng `web/deploy/vis-web-deploy.sh --apply` + kiểm sống HTTPS
  (`/`, `/en/`, `/ja/`, `/healthz`) và kiểm trình duyệt 1440×900 / 390×844:
  thuộc vận hành phát hành, không chặn hợp nhất mã.
- Chuỗi REPL/edge còn cứng trong `repl.js` (thông điệp chi tiết) — gói `v0.5.1`.
- Chuyển tiếp `v0.5.1` (`ST-835..837`) theo `KE-HOACH-PHAT-HANH-VA-TOI-UU.md` §2.

## 5. Cổng nghiệm thu của sóng

- `./bin/vis-web-build --apply` PASS (link nội bộ dist đạt; wasm gzip-9 1659351 B ≤ 2097152 B; `node --check` mọi JS đạt).
- `./bin/vis-targets --wasm` (ST-829): sem 390/390, suite 30/30, conformance 404×2, `rc=0`.
- `bin/vis-docs-check` OK (830 liên kết / 140 tệp); `doc-examples` giữ `BLOCK_COUNT = 31`.
- Smoke khối mã: README EN/JA 11/11 + `docs/en` 12/12 + lũy kế `docs/en`+`docs/ja` 24/24 qua `vis check`.
- `./vis-dev gate --fast` chạy tại HEAD sổ sách (ghi trong `[ST-00]` chốt R162).

## 6. Kết luận

Sóng W (`VD-863`) hoàn tất phía mã + tài liệu trong repo: web ba ngữ, README
ba ngữ, tài liệu lõi ba ngữ, chẩn đoán WASM đa ngữ. Việc còn lại là vận hành
deploy `jp` và chuyển tiếp `v0.5.1` (`ST-835..837`).
