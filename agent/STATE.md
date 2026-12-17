<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R189-viscript.md`](reports/R189-viscript.md); `ST-1241` DONE — chốt Sóng 0.9-A; `ST-1242..ST-1245` DONE — chốt Sóng 0.9-B (`R187`); `ST-1246` DONE — 0.9-C Pre-Freeze + phát hành `v0.9.0` (`R188`); `ST-1247`/`ST-1248` DONE — `0.10-0` tài liệu & hợp đồng; `ST-1249`/`ST-1250` DONE — `0.10-1` vá review & dọn drift ([`R190-viscript.md`](reports/R190-viscript.md))); [`QUEUE.md`](QUEUE.md) — hàng việc (`1648` hàng, cuối `ST-1250` DONE; hoàn tất gần nhất `ST-1250` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-931`, 920 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — lộ trình hậu-`v0.6.0` (lịch sử) + **đích hiện hành `v1.0.0`** (kế hoạch `v0.9.0` `VD-927/928/929` §4c đã DONE; `v0.9.0` phát hành 2026-12-18, tag annotated `v0.9.0`; trước đó `v0.8.0` phát hành 2026-12-17 `ffe0a462`).

> **Chế độ hiện hành (2026-12-18, `VD-931`)**: **`v0.9.0` đã phát hành** (tag annotated local `v0.9.0`, 2026-12-18; mốc mã `4e577ff7`, bản chốt tài liệu `f9eaeac1`). Lộ trình `0.9-0` → `0.9-A` (`ST-1233`..`ST-1241`, `R186`) → `0.9-B` (`ST-1242`..`ST-1245`, `R187`) → `0.9-C` (`R188`) **DONE**; `0.10-0` (`ST-1247`/`ST-1248`, `R189`) và `0.10-1` (`ST-1249` vá review C11/C12/test UTF-8/benchmark yên tĩnh, `ST-1250` dọn drift tài liệu/web, `R190`) **DONE**; `API-STD 461/29`, `API-CODES=59`, `VBC1=2`, `Value 32B`, 0 unsafe, 1 dep ngoài `regex-lite`, R8=37/40, `1648` hàng QUEUE (cuối `ST-1250`). Đích kế tiếp: tiếp tục chuẩn bị `0.10.0` tiến tới `1.0.0` (không bump/tag khi chưa được duyệt); không retag `v0.1.0..v0.8.0`. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`DECISIONS.md`](DECISIONS.md) (`VD-927..931`), [`R189-viscript.md`](reports/R189-viscript.md).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
