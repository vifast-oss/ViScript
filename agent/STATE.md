<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> Bản tóm tắt ngắn cho Agent 0/2. Lịch sử dài nằm ở `agent/archive/state/`; không sửa archive (`VD-142`).

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh, bản phát hành, quy trình hiện hành.
2. [`ROADMAP.md`](ROADMAP.md) — hạng mục, việc kế, bất biến.
3. [`reports/`](reports/) — báo cáo vòng mới nhất ([`R201-viscript.md`](reports/R201-viscript.md)) và sổ việc (`1687` hàng, cuối `ST-1289` DONE; hoàn tất gần nhất `ST-1289` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-949`) và chỉ mục.
5. [`BOI-CANH-NHANH.md`](BOI-CANH-NHANH.md) — gói bối cảnh một lần cho Agent 0 chat-only; [`MAU-BAN-GIAO-A0.md`](MAU-BAN-GIAO-A0.md) — mẫu bàn giao.

> **Chế độ hiện hành (2026-12-18, `VD-945..949`)**: **`v0.11.0` đã phát hành** (tag annotated `v0.11.0` tại `aa3862e40`, đã push; GitHub Release `Latest` 14 asset ký Ed25519; web live `build-20261218133646`). Quy trình còn **Agent 0 + Agent 2** (Agent 1 đã nghỉ; `antigravity-planner` không còn vai Agent 0, chỉ chat-only handoff). Guide web render động từ Markdown `docs/<lang>/guide/*.md`; **toàn bộ nav/language switcher/hreflang/meta/Content-Language SSR** (bỏ `lang-detect.js`), GitHub link theo ngôn ngữ; admin dashboard theo múi giờ trình duyệt (`vis-tz`/`vis-tz-name`, chọn máy chủ/trình duyệt). `API-STD 461/29`, `API-CODES=59`, `VBC1=2`, `Value 32B`, 0 unsafe, `R8=37/40`, `1687` hàng QUEUE (cuối `ST-1289` DONE; backlog `ST-1287/1288` sau 1.0.0). Đích kế tiếp: `1.0.0`; không retag `v0.1.0..v0.10.0`. **Đã có 3-OS native full PASS (`mps`/`psvn`/`ps`) + browser QA `agent-browser` + soak 10 vòng + fuzz parser 300s/lex 60s; chưa chạy soak 24h/fuzz 8h.** Đã phát hành GitHub Release `Latest` 14 asset (tải lại verify 13/13 + install E2E live PASS) và deploy web `build-20261218133646` (live 5 ngữ/SSR/wasm khớp local). Chi tiết: [`ACTIVE.md`](ACTIVE.md), `R201`, `VD-945..949`.

> **Lịch sử các sóng** — xem [`archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md), [`archive/state/ACTIVE-2026-12-18.md`](archive/state/ACTIVE-2026-12-18.md) và [`archive/state/ROADMAP-2026-12-18.md`](archive/state/ROADMAP-2026-12-18.md).
