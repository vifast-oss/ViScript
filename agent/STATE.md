<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R163-viscript.md`](reports/R163-viscript.md)); [`QUEUE.md`](QUEUE.md) — hàng việc (`1372` hàng, cuối `ST-838` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-864`, 853 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — lộ trình hậu-`v0.5.0` đã đánh số lại (`VD-864`: Sóng B `v0.5.1` `ST-835`/`ST-839..840` → Pha 3 `ST-841..846` → Pha 4 `ST-847..855`); chỉ thị Sóng W đã xong ở [`CHI-THI-WEB-VA-DA-NGU-v0.5.md`](CHI-THI-WEB-VA-DA-NGU-v0.5.md).

> **Chế độ hiện hành (2026-12-14, `VD-601..864` — ST-557..834, ST-836..838 ĐÃ ĐÓNG · API-STD 419/27 · `1372` hàng QUEUE (cuối `ST-838` DONE) · SO-NO `252 = 0/246/0/5/1` · `v0.5.0` ĐÃ PHÁT HÀNH Latest 2026-12-13)**: Sóng W (`ST-829..834`, `R162`) và Sóng W2 (`ST-836..838`, `R163`: đa ngữ 5 ngôn ngữ `vi/en/ja/zh/ko` ở chẩn đoán/web/README/docs + `web/i18n/<lang>.js` + máy chủ web ViScript `web/server/main.vis`) đã hoàn tất. Ưu tiên kế tiếp (`VD-864`): **Sóng B `v0.5.1`** (`ST-835` CST quick-fix `VS0402` + `visup` guard, `ST-839` REPL state bền + `BLOCKED-ENV`, `ST-840` soundness biên HOF + `ADR-019` + hardening `web/server/main.vis` & deploy `jp`) → Pha 3 hiệu năng (`ST-841..846`) → Pha 4 (`ST-847..855`) theo [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md). Cổng hiện hành: `./vis-dev gate --fast` + `bin/vis-web-build --apply` + `vis-docs-check` + `./bin/vis-targets --wasm` (390/390). Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=57, `PHIEN_BAN` bản `…msgid-lspmatch` (ghim `c67a1bcc…`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R163-viscript.md`](reports/R163-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-850..864`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
