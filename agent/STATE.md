<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> Bản tóm tắt ngắn cho Agent 0/2. Lịch sử dài nằm ở `agent/archive/state/`; không sửa archive (`VD-142`).

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh, bản phát hành, quy trình hiện hành.
2. [`ROADMAP.md`](ROADMAP.md) — hạng mục, việc kế, bất biến.
3. [`reports/`](reports/) — báo cáo vòng mới nhất ([`R202-viscript.md`](reports/R202-viscript.md)) và sổ việc (`1766` hàng, cuối `ST-1368` DONE; hoàn tất gần nhất `ST-1368` DONE; kế hoạch 0.12.0 ở [`KE-HOACH-0.12.0.md`](KE-HOACH-0.12.0.md), kế hoạch 0.13.0 ở [`KE-HOACH-0.13.0.md`](KE-HOACH-0.13.0.md)).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-1004`) và chỉ mục.
5. [`BOI-CANH-NHANH.md`](BOI-CANH-NHANH.md) — gói bối cảnh một lần cho Agent 0 chat-only; [`MAU-BAN-GIAO-A0.md`](MAU-BAN-GIAO-A0.md) — mẫu bàn giao.

> **Chế độ hiện hành (2026-12-19, `VD-1000..1004`)**: **`v0.11.0` vẫn là bản công khai hiện hành** (tag annotated `aa3862e40`, đã push; GitHub Release `Latest` 14 asset ký Ed25519; web live `build-20261218133646`) cho tới khi phát hành xong **`v0.12.0`**. **`v0.12.0` đang Pre-Freeze** theo `VD-1000`: 50 sóng `0.12-0..0.12-50` DONE + sóng `0.12-4` (`ST-1361..1368`: bump `0.12.0`, tài liệu 5 ngữ, sửa flake macOS `VD-1003`, sửa tương thích Windows `VD-1004`); local Pre-Freeze PASS (`gate --fast`, `vis-diff 100k lech=0`, clippy, targets/WASI `390/390`+`30/30`+`404×2`, `web-build --apply`, soak `10/10` 853s, fuzz parser 300s/lex 60s, browser QA, staging self-test); macOS full `54fad90ef` PASS; Windows targeted `e450062c9` PASS; còn full gate cuối 3-OS + build/ký 14 asset + tag/push/GitHub Release/deploy web. **Bất biến**: `API-STD 461/29`, `API-CODES=59`, `VBC1=2`, `Value 32B`, 0 `unsafe`, 0 dep Cargo mới, `R8=37/40`, max `src/` 985 dòng (`goi_y.rs`), `1766` hàng QUEUE (cuối `ST-1368` DONE), không `vis migrate`, không retag `v0.1.0..v0.11.0`. **Kế tiếp `v0.13.0`** theo `VD-1001` ([`KE-HOACH-0.13.0.md`](KE-HOACH-0.13.0.md), trọng tâm `ref[T]`/`weak[T]` sau ADR-034; chờ Agent 0 Q1–Q5; không `1.0.0`; không `datetime/instant`, `Future/Iterator`, `ST-1288` nếu chưa có VD riêng). `VD-1002`: `antigravity-planner`/`agy` mặc định `gemini-helium-xhigh` (không phải Agent 0). **Chưa chạy soak 24h/fuzz 8h** — không tuyên bố hoàn tất bộ cổng phát hành đầy đủ. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`BOI-CANH-NHANH.md`](BOI-CANH-NHANH.md), [`reports/R202-viscript.md`](reports/R202-viscript.md), [`JOURNAL/2026-12-19-v0.12.0-release.md`](JOURNAL/2026-12-19-v0.12.0-release.md), `VD-1000..1004`.

> **Lịch sử các sóng** — xem [`archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md), [`archive/state/ACTIVE-2026-12-18.md`](archive/state/ACTIVE-2026-12-18.md), [`archive/state/ROADMAP-2026-12-18.md`](archive/state/ROADMAP-2026-12-18.md), [`archive/INDEX.md`](archive/INDEX.md).
