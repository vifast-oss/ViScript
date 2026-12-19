<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> Bản tóm tắt ngắn cho Agent 0/2. Lịch sử dài nằm ở `agent/archive/state/`; không sửa archive (`VD-142`).

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh, bản phát hành, quy trình hiện hành.
2. [`ROADMAP.md`](ROADMAP.md) — hạng mục, việc kế, bất biến.
3. [`reports/`](reports/) — báo cáo vòng mới nhất ([`R202-viscript.md`](reports/R202-viscript.md)) và sổ việc (`1766` hàng, cuối `ST-1368` DONE; hoàn tất gần nhất `ST-1368` DONE; kế hoạch 0.12.0 ở [`KE-HOACH-0.12.0.md`](KE-HOACH-0.12.0.md), kế hoạch 0.13.0 ở [`KE-HOACH-0.13.0.md`](KE-HOACH-0.13.0.md)).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-1005`) và chỉ mục.
5. [`BOI-CANH-NHANH.md`](BOI-CANH-NHANH.md) — gói bối cảnh một lần cho Agent 0 chat-only; [`MAU-BAN-GIAO-A0.md`](MAU-BAN-GIAO-A0.md) — mẫu bàn giao.

> **Chế độ hiện hành (2026-12-19, `VD-1000..1005`)**: **`v0.12.0` ĐÃ PHÁT HÀNH** (tag annotated `v0.12.0` object `a6e361d5…` trỏ `9079e4735`, push thường `main`+tag; GitHub Release `Latest` 14 asset ký Ed25519 https://github.com/vifast-oss/ViScript/releases/tag/v0.12.0; tải lại verify 13/13 + E2E cài live PASS; web deploy `build-20261219110823`, live 5 ngữ/reference 461/wasm `ec953d0f…`/`/healthz` PASS). `v0.11.0` (`aa3862e40`, web `build-20261218133646`) giữ lịch sử, không retag. `0.12-0..0.12-50` DONE + sóng `0.12-4` (`ST-1361..1368`: bump `0.12.0`, tài liệu 5 ngữ, sửa flake macOS `VD-1003`, sửa tương thích Windows `VD-1004`, 3-OS full `9079e4735` PASS, 14 asset ký, tag/push/Release/deploy `VD-1005`). **Bất biến**: `API-STD 461/29`, `API-CODES=59`, `VBC1=2`, `Value 32B`, 0 `unsafe`, 0 dep Cargo mới, `R8=37/40`, max `src/` 985 dòng (`goi_y.rs`), `1766` hàng QUEUE (cuối `ST-1368` DONE), không `vis migrate`, không retag `v0.1.0..v0.12.0`. **Kế tiếp `v0.13.0`** theo `VD-1001` ([`KE-HOACH-0.13.0.md`](KE-HOACH-0.13.0.md), trọng tâm `ref[T]`/`weak[T]` sau ADR-034; chờ Agent 0 Q1–Q5; không `1.0.0`; không `datetime/instant`, `Future/Iterator`, `ST-1288` nếu chưa có VD riêng). `VD-1002`: `antigravity-planner`/`agy` mặc định `gemini-helium-xhigh` (không phải Agent 0). **Chưa chạy soak 24h/fuzz 8h** — không tuyên bố hoàn tất bộ cổng phát hành đầy đủ. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`BOI-CANH-NHANH.md`](BOI-CANH-NHANH.md), [`reports/R202-viscript.md`](reports/R202-viscript.md), [`JOURNAL/2026-12-19-v0.12.0-release.md`](JOURNAL/2026-12-19-v0.12.0-release.md), `VD-1000..1005`.

> **Lịch sử các sóng** — xem [`archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md), [`archive/state/ACTIVE-2026-12-18.md`](archive/state/ACTIVE-2026-12-18.md), [`archive/state/ROADMAP-2026-12-18.md`](archive/state/ROADMAP-2026-12-18.md), [`archive/INDEX.md`](archive/INDEX.md).
