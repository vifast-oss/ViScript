<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R146-viscript.md`](reports/R146-viscript.md)); [`QUEUE.md`](QUEUE.md) — hàng việc (`1088` hàng, cuối `ST-552` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-12, `VD-601..634` — ST-550/551/552/553 ĐÃ ĐÓNG · API-STD 340/26 · `1088` hàng QUEUE (cuối `ST-552` DONE) · SO-NO `252 = 6/241/0/4/1` · tag/release PAUSED theo `VD-634`)**: thêm `list.first/last` + `map.get` (API 340); F2 fusion đọc listbench (pre-F1→F2 260→54 ms, canonical 13→2 ms); 4 ví dụ net/http/fs/sqlite + smoke 132/132; chốt i18n phase 1 không `VIS_LANG`. Cổng hiện hành: `./vis-dev gate --fast` trên `ps` bắt buộc mỗi lát + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM; `psvn`/3-OS chỉ khi Pha Phát hành (`VD-618`); không soak dài/fuzz dài. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=57, `PHIEN_BAN` bản `…-unk1-2026-12-11` (ghim `6ff4ad08…`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R146-viscript.md`](reports/R146-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-601..634`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
