<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R185-viscript.md`](reports/R185-viscript.md); `ST-1166` DONE); [`QUEUE.md`](QUEUE.md) — hàng việc (`1644` hàng, cuối `ST-1245` READY; hoàn tất gần nhất `ST-1240` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-929`, 918 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — lộ trình hậu-`v0.6.0` (lịch sử) + **đích hiện hành `v0.9.0`** (`VD-927/928/929`, §4c, 0.9-0 rồi 0.9-A/0.9-B/0.9-C). `v0.8.0` đã phát hành 2026-12-17 (`ffe0a462`).

> **Chế độ hiện hành (2026-12-18, `VD-929`)**: **`v0.8.0` đã phát hành** (tag `ffe0a462`, 2026-12-17). `main` `f09ebf70` hậu v0.8.0: `0.9-0` DONE, `0.9-A` A1 DONE (`ST-1233` + `ST-1234`), A2 DONE (`ST-1235`..`ST-1237`), A3 `ST-1238`..`ST-1240` DONE; kế tiếp `ST-1241` (tách lõi nóng VM/interp + chốt Sóng 0.9-A). Đích kế tiếp **`v0.9.0`** (0.9-0/0.9-A/0.9-B/0.9-C). Bất biến giữ nguyên: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài `regex-lite`, R8=37/40, API-CODES=59, API-STD 461/29, `1644` hàng QUEUE (cuối `ST-1245`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`DECISIONS.md`](DECISIONS.md) (`VD-927..929`), [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) §4c.

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
