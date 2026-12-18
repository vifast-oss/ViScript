<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ROADMAP — dòng ViScript (bàn giao Agent 0/2)

> **Trạng thái hiện hành (`VD-945..949`, 2026-12-18)**: **`v0.11.0` ĐÃ PHÁT HÀNH** (tag annotated `v0.11.0` tại `aa3862e40`, đã push; GitHub Release `Latest` 14 asset ký Ed25519; web live `build-20261218133646`): tài liệu tiếng Việt là chuẩn, giữ đủ 5 ngữ; guide web là Markdown duy nhất trong `docs/<lang>/guide/`, render động; quy trình còn Agent 0 + Agent 2; language switcher/nav/hreflang/meta **SSR hoàn toàn** (bỏ `lang-detect.js`); GitHub link theo ngôn ngữ; admin dashboard theo múi giờ trình duyệt có tên IANA + chọn máy chủ/trình duyệt. **Đã có 3-OS native full + browser QA + soak 10 vòng + fuzz ngắn; chưa chạy soak 24h/fuzz 8h.** **Đích kế tiếp: `1.0.0`**.

## 1. Hạng mục và mức thật

| Hạng mục | Trạng thái | Ghi chú |
|---|---|---|
| Ngôn ngữ & trình biên dịch | ỔN ĐỊNH | parser/CST, HIR, hệ kiểu, bytecode VBC1 v2, VM/interp |
| Thư viện chuẩn | ĐÓNG BĂNG 0.11 | `API-STD = 461/29`, `API-CODES = 59`; không thêm API nếu chưa có VD |
| CLI / DX / công cụ | ỔN ĐỊNH | `vis run/check/fmt/test/bench/doc/repl/bundle`, LSP, REPL |
| Gói & phát hành | ỔN ĐỊNH | `vis.toml`, `vis.lock` v4, `$VIS_HOME` store, `visup` v2, chữ ký Ed25519 |
| Web & playground | ĐÃ TINH GỌN 0.11 | guide render động từ `docs/`; trang chủ/playground/mini-game/reference tĩnh; 5 ngữ; manifest `i18n/languages.json`; ngôn ngữ SSR + GitHub link theo ngữ; admin theo múi giờ trình duyệt (`vis-tz`/`vis-tz-name`, chọn máy chủ/trình duyệt) |
| Tài liệu | ĐÃ TINH GỌN 0.11 | Việt canonical; `docs/en|ja|zh|ko` giữ lõi; `docs/archive` lịch sử; liên kết và cổng tự động |
| Backlog sau 1.0.0 | ĐÃ GHI NHẬN | `ST-1287` mở rộng route docs sau 1.0.0; `ST-1288` tách lịch sử QUEUE/DECISIONS/SO-NO + tooling |
| Kiểm thử & cổng | XANH (local + 3-OS) | gate --fast, vis-diff 100k, clippy, vis-targets/WASI, 3-OS full (`mps`/`psvn`/`ps`), browser QA `agent-browser`, soak 10 vòng, fuzz parser 300s/lex 60s, release staging, web-sync/docs/state/report-check |
| Quy trình agent | ĐÃ TINH GỌN 0.11 | còn Agent 0 + Agent 2; Agent 1 nghỉ; bàn giao chat-only một tệp |

## 2. Việc tiếp theo tới `1.0.0`

1. Giữ bất biến công khai (`API-STD`, `API-CODES`, `VBC1`, lock v4, `Value` 32B, 0 `unsafe`, 0 dep mới).
2. Mọi thay đổi ngữ nghĩa/API/SPEC phải qua Agent 0 (gói [`BOI-CANH-NHANH.md`](BOI-CANH-NHANH.md) + [`MAU-BAN-GIAO-A0.md`](MAU-BAN-GIAO-A0.md)).
3. Trước khi phát hành đầy đủ: bổ sung soak 24h/fuzz 8h còn thiếu (3-OS native full/clippy/soak 10 vòng/fuzz ngắn đã PASS cho 0.11.0); không tuyên bố hoàn tất bộ cổng phát hành đầy đủ khi chưa có soak/fuzz dài.
4. Không hồi sinh các quy trình đã bỏ (Agent 1, fleet Beam/Iceman, `antigravity-planner` làm Agent 0, pipeline Markdown trùng lặp hay HTML nội dung guide tĩnh).

## 3. Bất biến

- **Bất biến**: `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dep Cargo ngoài mới (trừ `regex-lite` lịch sử), `R8 ≤ 40` (hiện 37/40), R1 cứng 1500 dòng, 0 tệp >1.000 dòng trong `crates/*/src`; không `vis migrate`, không retag `v0.1.0..v0.10.0`.
- **Bất biến tài liệu**: `docs/` là nguồn duy nhất cho GitHub và website; không thêm lại bản dịch HTML nội dung guide tĩnh; commit viết tiếng Việt có dấu, tách `[ST-00]` khỏi `[ST-###]`.

Lịch sử lộ trình dài (0.1–0.10, từng sóng) nằm ở [`archive/state/ROADMAP-2026-12-18.md`](archive/state/ROADMAP-2026-12-18.md).
